//! The calendar: concerts, rehearsals and the like by day, with the songs of
//! each one's set right there.

use super::panels::primary_button;
use super::*;
use crate::gigs::{self, Gig, GigKind};
use crate::widgets::kind_color;
use chrono::{Datelike, NaiveDate};
use egui::text::{LayoutJob, TextWrapping};

pub(crate) struct CalState {
    today: NaiveDate,
    /// First day of the month on show.
    month: NaiveDate,
    /// The day looked at.
    day: NaiveDate,
    edit: Option<Draft>,
}

/// An event being written.
struct Draft {
    gig: Gig,
    /// As it was when the form opened.
    was: Gig,
    /// Make a set for it when it is saved.
    new_set: bool,
    /// The bands to choose from, while that list is open.
    bands: Option<Vec<String>>,
    /// The name was typed, so the list shows only the ones like it.
    typed: bool,
    sets_open: bool,
    days_open: bool,
    month: NaiveDate,
    bad_time: bool,
    ask_delete: bool,
}

/// What was tapped; done after everything is drawn.
enum Act {
    Day(NaiveDate),
    Month(i32),
    New,
    Edit(Gig),
    Play(usize, usize),
    Songs(usize),
}

impl CalState {
    pub(super) fn new(shot: bool) -> Self {
        // pictures are always of the same day
        let today = if shot { NaiveDate::from_ymd_opt(2027, 1, 7) } else { None }.unwrap_or_else(|| chrono::Local::now().date_naive());
        let day = if shot { NaiveDate::from_ymd_opt(2027, 1, 10).unwrap_or(today) } else { today };
        CalState { today, month: gigs::month_step(today, 0), day, edit: None }
    }
}

impl Draft {
    fn new(gig: Gig, today: NaiveDate) -> Self {
        let month = gigs::month_step(gigs::parse(&gig.date).unwrap_or(today), 0);
        Draft { was: gig.clone(), gig, new_set: false, bands: None, typed: false, sets_open: false, days_open: false, month, bad_time: false, ask_delete: false }
    }
}

fn kind_name(k: GigKind) -> &'static str {
    match k {
        GigKind::Concert => tr("Concerto"),
        GigKind::Rehearsal => tr("Ensaio"),
        GigKind::Festival => tr("Festival"),
        GigKind::Party => tr("Festa"),
        GigKind::Church => tr("Igreja"),
        GigKind::Lesson => tr("Aula"),
        GigKind::Recording => tr("Gravação"),
        GigKind::Other => tr("Outro"),
    }
}

fn month_name(d: NaiveDate) -> &'static str {
    match d.month() {
        1 => tr("Janeiro"),
        2 => tr("Fevereiro"),
        3 => tr("Março"),
        4 => tr("Abril"),
        5 => tr("Maio"),
        6 => tr("Junho"),
        7 => tr("Julho"),
        8 => tr("Agosto"),
        9 => tr("Setembro"),
        10 => tr("Outubro"),
        11 => tr("Novembro"),
        _ => tr("Dezembro"),
    }
}

fn weekday_names() -> [&'static str; 7] {
    [tr("Segunda-feira"), tr("Terça-feira"), tr("Quarta-feira"), tr("Quinta-feira"), tr("Sexta-feira"), tr("Sábado"), tr("Domingo")]
}

/// "Domingo, 10 de janeiro"
fn day_name(d: NaiveDate) -> String {
    // only English writes its months with a capital
    let month = if crate::i18n::language() == 0 { month_name(d).to_string() } else { month_name(d).to_lowercase() };
    crate::tf!("{w}, {d} de {m}", w = weekday_names()[d.weekday().num_days_from_monday() as usize], d = d.day(), m = month)
}

/// What an event is called when no name was written.
fn gig_title(g: &Gig) -> String {
    if !g.title.trim().is_empty() {
        g.title.trim().to_string()
    } else if let Some(s) = &g.set {
        s.clone()
    } else if !g.band.trim().is_empty() {
        g.band.trim().to_string()
    } else {
        kind_name(g.kind).to_string()
    }
}

/// The event's band, unless its name says it already.
fn gig_band(g: &Gig) -> Option<&str> {
    let b = g.band.trim();
    (!b.is_empty() && gig_title(g).to_lowercase() != b.to_lowercase()).then_some(b)
}

/// Text on one line, cut with "…" when it is wider than `width`.
fn line(ui: &Ui, text: &str, font: FontId, col: Color32, width: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::simple_singleline(text.replace('\n', " "), font, col);
    job.wrap = TextWrapping::truncate_at_width(width.max(4.0));
    ui.fonts(|f| f.layout_job(job))
}

fn put(ui: &Ui, g: std::sync::Arc<egui::Galley>, left_center: egui::Pos2) {
    ui.painter().galley(pos2(left_center.x, left_center.y - g.size().y / 2.0), g, Color32::WHITE);
}

/// "‹" or "›".
fn arrow(ui: &mut Ui, c: egui::Pos2, id: &str, right: bool) -> bool {
    let resp = ui.interact(Rect::from_center_size(c, vec2(46.0, 44.0)), ui.id().with(id), Sense::click());
    ui.painter().rect_filled(Rect::from_center_size(c, vec2(38.0, 36.0)), CornerRadius::same(5), anim::mix(LIST_ROW, SEGMENTED_TRACK, anim::hover(ui, &resp)));
    let k = if right { 1.0 } else { -1.0 };
    let pts = vec![pos2(c.x - 3.0 * k, c.y - 6.5), pos2(c.x + 3.5 * k, c.y), pos2(c.x - 3.0 * k, c.y + 6.5)];
    ui.painter().add(Shape::line(pts, Stroke::new(2.2_f32, MENUBAR_FG)));
    resp.clicked()
}

/// A line that can be chosen, lit when it is the one in use.
fn pick_row(ui: &mut Ui, label: &str, selected: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    let bg = if selected { LIST_SELECTED } else { anim::mix(LIST_ROW, SEGMENTED_TRACK, anim::hover(ui, &resp)) };
    ui.painter().rect_filled(r.shrink2(vec2(0.0, 1.0)), CornerRadius::same(5), bg);
    let g = line(ui, label, FontId::proportional(15.0), if selected { APP_COLOR } else { LIST_TEXT }, r.width() - 28.0);
    put(ui, g, pos2(r.left() + 14.0, r.center().y));
    resp.clicked()
}

fn field_label(ui: &mut Ui, text: &str) {
    ui.add_space(12.0);
    ui.label(RichText::new(text).size(13.5).color(DARK_LABEL));
    ui.add_space(3.0);
}

/// A kind of event, with its picture.
fn kind_chip(ui: &mut Ui, kind: GigKind, selected: bool) -> bool {
    let col = if selected { ON_ACCENT } else { MENUBAR_FG };
    let g = ui.painter().layout_no_wrap(kind_name(kind).to_string(), FontId::proportional(15.0), col);
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 50.0, 38.0), Sense::click());
    let bg = if selected { kind_color(kind) } else { anim::mix(LIST_ROW, SEGMENTED_TRACK, anim::hover(ui, &resp)) };
    ui.painter().rect_filled(r, CornerRadius::same(6), bg);
    draw_kind_icon(ui.painter(), kind, pos2(r.left() + 21.0, r.center().y), 18.0, if selected { ON_ACCENT } else { kind_color(kind) });
    put(ui, g, pos2(r.left() + 37.0, r.center().y));
    resp.clicked()
}

/// The month's name between its arrows; -1 or 1 when one was tapped. The row
/// leaves `spare` points at the right for something else.
fn month_head(ui: &mut Ui, month: NaiveDate, spare: f32) -> (i32, Rect) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
    let mut by = 0;
    if arrow(ui, pos2(r.left() + 20.0, r.center().y), "before", false) {
        by = -1;
    }
    let g = line(ui, &format!("{} {}", month_name(month), month.year()), bold(20.0), MENUBAR_FG, r.width() - 116.0 - spare);
    let w = g.size().x;
    put(ui, g, pos2(r.left() + 54.0, r.center().y));
    // at the same place whatever the month's name is
    let x = (r.left() + 54.0 + w.max(150.0) + 34.0).min(r.right() - spare - 20.0);
    if arrow(ui, pos2(x, r.center().y), "after", true) {
        by = 1;
    }
    (by, r)
}

fn weekday_heads(ui: &mut Ui, width: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(width, 24.0), Sense::hover());
    let w = width / 7.0;
    for (i, name) in weekday_names().into_iter().enumerate() {
        let short: String = name.chars().take(if w > 40.0 { 3 } else { 1 }).collect();
        let c = pos2(r.left() + (i as f32 + 0.5) * w, r.center().y);
        ui.painter().text(c, Align2::CENTER_CENTER, short, FontId::proportional(13.0), DARK_LABEL);
    }
}

/// The number of a day: in a filled circle when it is today.
fn day_number(ui: &Ui, c: egui::Pos2, d: NaiveDate, today: bool, dim: bool) {
    if today {
        ui.painter().circle_filled(c, 12.5, APP_COLOR);
    }
    let col = if today { ON_ACCENT } else if dim { SEGMENTED_TRACK.gamma_multiply(2.0) } else { LIST_TEXT };
    bold_text(ui.painter(), c, Align2::CENTER_CENTER, &d.day().to_string(), 14.0, col);
}

/// A small month to choose a day from.
fn small_month(ui: &mut Ui, month: &mut NaiveDate, day: NaiveDate, today: NaiveDate) -> Option<NaiveDate> {
    let mut chosen = None;
    let (by, _) = month_head(ui, *month, 0.0);
    if by != 0 {
        *month = gigs::month_step(*month, by);
    }
    let width = ui.available_width().min(420.0);
    weekday_heads(ui, width);
    let w = width / 7.0;
    for week in gigs::month_grid(*month) {
        let (r, _) = ui.allocate_exact_size(vec2(width, 40.0), Sense::hover());
        for (i, d) in week.into_iter().enumerate() {
            let cell = Rect::from_min_size(pos2(r.left() + i as f32 * w, r.top()), vec2(w, 40.0)).shrink(1.5);
            let resp = ui.interact(cell, ui.id().with(("small day", d)), Sense::click());
            let bg = if d == day { LIST_SELECTED } else { anim::mix(LIST_ROW, SEGMENTED_TRACK, anim::hover(ui, &resp)) };
            ui.painter().rect_filled(cell, CornerRadius::same(5), bg);
            day_number(ui, cell.center(), d, d == today, d.month() != month.month());
            if resp.clicked() {
                chosen = Some(d);
            }
        }
    }
    chosen
}

impl PalcoApp {
    pub(super) fn calendar_title(&self) -> &'static str {
        match &self.calendar.edit {
            None => tr("Calendário"),
            Some(d) if d.was.uid.is_empty() && d.was.set.is_none() => tr("Novo evento"),
            Some(_) => tr("Editar evento"),
        }
    }

    pub(super) fn calendar_size(&self, screen: egui::Vec2) -> egui::Vec2 {
        if self.calendar.edit.is_some() {
            // tall enough for the buttons to show with both lists closed
            vec2(620.0, 700.0)
        } else if screen.x < screen.y {
            // held upright, the month and the day are one above the other
            vec2(1160.0, 1240.0)
        } else {
            vec2(1160.0, 860.0)
        }
    }

    /// From the form back to the month, keeping what was written; false when
    /// there is no form open.
    pub(super) fn calendar_back(&mut self, now: f64) -> bool {
        if self.panel != Some(Panel::Calendar) {
            return false;
        }
        let Some(d) = &mut self.calendar.edit else { return false };
        if gigs::tidy_time(&d.gig.time).is_none() {
            d.gig.time = d.was.time.clone();
        }
        if d.gig == d.was && !d.new_set {
            self.calendar.edit = None;
        } else {
            self.calendar_save(now);
        }
        true
    }

    /// For the pictures: the form of the first event there is.
    pub(super) fn calendar_edit_first(&mut self) {
        let gig = self.lib.gigs.first().cloned().unwrap_or_default();
        self.calendar.edit = Some(Draft::new(gig, self.calendar.today));
    }

    pub(super) fn calendar_panel(&mut self, ui: &mut Ui, now: f64) {
        if self.calendar.edit.is_some() {
            self.calendar_form(ui, now);
            return;
        }
        let mut acts = Vec::new();
        let width = ui.available_width();
        let height = ui.clip_rect().height();
        if width >= 860.0 {
            // the month at the left, the day at the right
            let day_w = (width * 0.34).clamp(270.0, 360.0);
            let top = ui.cursor().min;
            let tall = 100_000.0;
            let mut left = ui.new_child(UiBuilder::new().id_salt("month").max_rect(Rect::from_min_size(top, vec2(width - day_w - 20.0, tall))).layout(Layout::top_down(Align::Min)));
            self.month_view(&mut left, height - 24.0, &mut acts);
            let mut right = ui.new_child(UiBuilder::new().id_salt("day").max_rect(Rect::from_min_size(pos2(top.x + width - day_w, top.y), vec2(day_w, tall))).layout(Layout::top_down(Align::Min)));
            self.day_view(&mut right, &mut acts);
            ui.advance_cursor_after_rect(left.min_rect().union(right.min_rect()));
        } else {
            self.month_view(ui, height * 0.62, &mut acts);
            ui.add_space(14.0);
            self.day_view(ui, &mut acts);
        }
        for a in acts {
            // a list lying over the song would hide it
            if matches!(a, Act::Play(..)) && !self.songs_docked(ui.ctx()) {
                self.songs_open = false;
            }
            self.calendar_do(a, now);
        }
    }

    fn calendar_do(&mut self, act: Act, now: f64) {
        let c = &mut self.calendar;
        match act {
            Act::Day(d) => {
                c.day = d;
                c.month = gigs::month_step(d, 0);
            }
            Act::Month(by) => c.month = gigs::month_step(c.month, by),
            Act::New => {
                let gig = Gig { date: gigs::iso(c.day), ..Default::default() };
                c.edit = Some(Draft::new(gig, c.today));
            }
            Act::Edit(g) => c.edit = Some(Draft::new(g, c.today)),
            Act::Play(si, pos) => {
                if let Some(id) = self.lib.sets.get(si).and_then(|s| s.songs.get(pos)).copied() {
                    self.leave_for_song();
                    self.active_set = Some(si);
                    self.paused_set = None;
                    self.set_pos = pos;
                    self.open_song(id, now);
                }
            }
            Act::Songs(si) => {
                self.leave_for_song();
                self.show_tab(1, Some(si), false);
                self.set_pick = true;
                self.songs_open = true;
            }
        }
    }

    fn leave_for_song(&mut self) {
        self.panel = None;
        #[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))]
        {
            self.studio.open = false;
        }
    }

    fn month_view(&self, ui: &mut Ui, height: f32, acts: &mut Vec<Act>) {
        ui.spacing_mut().item_spacing.y = 0.0;
        let c = &self.calendar;
        let width = ui.available_width();
        let (by, head) = month_head(ui, c.month, 84.0);
        if by != 0 {
            acts.push(Act::Month(by));
        }
        // back to today, at the right
        let r = Rect::from_min_max(pos2(head.right() - 76.0, head.center().y - 18.0), pos2(head.right(), head.center().y + 18.0));
        let resp = ui.interact(r, ui.id().with("today"), Sense::click());
        ui.painter().rect_filled(r, CornerRadius::same(5), anim::mix(LIST_ROW, SEGMENTED_TRACK, anim::hover(ui, &resp)));
        let mut size = 14.0;
        while size > 10.0 && ui.painter().layout_no_wrap(tr("Hoje").into(), FontId::proportional(size), MENUBAR_FG).size().x > 68.0 {
            size -= 0.5;
        }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, tr("Hoje"), FontId::proportional(size), MENUBAR_FG);
        if resp.clicked() {
            acts.push(Act::Day(c.today));
        }
        ui.add_space(4.0);
        weekday_heads(ui, width);
        let weeks = gigs::month_grid(c.month);
        let h = ((height - 104.0) / weeks.len() as f32).clamp(56.0, 142.0);
        let w = width / 7.0;
        for week in weeks {
            let (row, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
            for (i, d) in week.into_iter().enumerate() {
                let cell = Rect::from_min_size(pos2(row.left() + i as f32 * w, row.top()), vec2(w, h)).shrink(1.5);
                if self.day_cell(ui, cell, d) {
                    acts.push(Act::Day(d));
                }
            }
        }
    }

    /// One day of the month: its number and what is on. True when tapped.
    fn day_cell(&self, ui: &mut Ui, r: Rect, d: NaiveDate) -> bool {
        let c = &self.calendar;
        let resp = ui.interact(r, ui.id().with(("day", d)), Sense::click());
        let other = d.month() != c.month.month();
        let base = if other { MENU_DARK_INSET } else { LIST_ROW };
        ui.painter().rect_filled(r, CornerRadius::same(5), anim::mix(base, SEGMENTED_TRACK, anim::hover(ui, &resp) * 0.8));
        if d == c.day {
            ui.painter().rect_stroke(r, CornerRadius::same(5), Stroke::new(2.0_f32, APP_COLOR), egui::StrokeKind::Inside);
        }
        day_number(ui, pos2(r.left() + 16.0, r.top() + 16.0), d, d == c.today, other);
        let list = self.lib.day_gigs(&gigs::iso(d));
        if list.is_empty() {
            return resp.clicked();
        }
        let fade = if other || d < c.today { 0.62 } else { 1.0 };
        let top = r.top() + 31.0;
        if r.width() >= 88.0 {
            // a strip for each event; the last one counts those that do not fit
            const STRIP: f32 = 22.0;
            let fit = (((r.bottom() - 3.0 - top) / STRIP) as usize).max(1);
            let shown = if list.len() > fit { fit - 1 } else { list.len() };
            // the room left under them is for the songs of each one's set
            const SONG: f32 = 16.0;
            let mut free = if shown < list.len() { 0 } else { ((r.bottom() - 4.0 - top - shown as f32 * STRIP) / SONG).max(0.0) as usize };
            let mut y = top;
            for g in list.iter().take(shown) {
                let s = Rect::from_min_size(pos2(r.left() + 4.0, y), vec2(r.width() - 8.0, STRIP - 2.0));
                y += STRIP;
                let col = kind_color(g.kind).gamma_multiply(fade);
                ui.painter().rect_filled(s, CornerRadius::same(4), anim::mix(base, kind_color(g.kind), 0.2 * fade));
                draw_kind_icon(ui.painter(), g.kind, pos2(s.left() + 11.0, s.center().y), 13.0, col);
                let text = if g.time.is_empty() || r.width() < 120.0 { gig_title(g) } else { format!("{} {}", g.time, gig_title(g)) };
                let t = line(ui, &text, FontId::proportional(12.5), LIST_TEXT.gamma_multiply(fade), s.width() - 25.0);
                put(ui, t, pos2(s.left() + 21.0, s.center().y));
                let songs = g.set.as_deref().and_then(|n| self.lib.set_named(n)).map(|si| self.lib.sets[si].songs.as_slice()).unwrap_or_default();
                let fits = if songs.len() > free { free.saturating_sub(1) } else { songs.len() };
                let mut lines: Vec<String> = songs.iter().take(fits).filter_map(|id| self.lib.song(*id)).map(crate::library::song_title).collect();
                if fits < songs.len() && free > 0 {
                    let n = songs.len() - fits;
                    lines.push(if fits > 0 { format!("+{n}") } else if n == 1 { tr("1 música").to_string() } else { crate::tf!("{n} músicas", n = n) });
                }
                for l in lines {
                    let t = line(ui, &l, FontId::proportional(12.0), LIST_SUB.gamma_multiply(fade), r.width() - 14.0);
                    put(ui, t, pos2(r.left() + 8.0, y + SONG / 2.0 - 1.0));
                    y += SONG;
                    free -= 1;
                }
            }
            if shown < list.len() {
                ui.painter().text(pos2(r.left() + 8.0, y + 9.0), Align2::LEFT_CENTER, format!("+{}", list.len() - shown), FontId::proportional(12.5), LIST_SUB);
            }
        } else {
            // a narrow cell only has room for the pictures
            let step = 20.0;
            let across = (((r.width() - 6.0) / step) as usize).max(1);
            let rows = (((r.bottom() - 2.0 - top) / step) as usize).max(1);
            let fit = across * rows;
            let shown = if list.len() > fit { fit - 1 } else { list.len() };
            let spot = |i: usize| pos2(r.left() + 3.0 + step * ((i % across) as f32 + 0.5), top + step * ((i / across) as f32 + 0.5));
            for (i, g) in list.iter().take(shown).enumerate() {
                draw_kind_icon(ui.painter(), g.kind, spot(i), 16.0, kind_color(g.kind).gamma_multiply(fade));
            }
            if shown < list.len() {
                ui.painter().text(spot(shown), Align2::CENTER_CENTER, format!("+{}", list.len() - shown), FontId::proportional(12.0), LIST_SUB);
            }
        }
        resp.clicked()
    }

    /// The day looked at: its events with their songs, then what comes next.
    fn day_view(&self, ui: &mut Ui, acts: &mut Vec<Act>) {
        ui.spacing_mut().item_spacing.y = 0.0;
        let c = &self.calendar;
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
        let g = line(ui, &day_name(c.day), bold(18.0), MENUBAR_FG, r.width());
        put(ui, g, pos2(r.left(), r.center().y));
        ui.add_space(4.0);
        let today = self.lib.day_gigs(&gigs::iso(c.day));
        if today.is_empty() {
            ui.label(RichText::new(tr("Nada marcado neste dia.")).size(15.0).color(EMPTY_TEXT));
            ui.add_space(10.0);
        }
        for (i, g) in today.iter().enumerate() {
            ui.push_id(("event", i), |ui| self.event_card(ui, g, acts));
            ui.add_space(10.0);
        }
        let add = egui::Button::new(RichText::new(tr("+ Marcar neste dia")).color(ON_ACCENT).size(16.0)).fill(APP_COLOR).min_size(vec2(ui.available_width(), 42.0));
        if ui.vertical_centered_justified(|ui| ui.add(add).clicked()).inner {
            acts.push(Act::New);
        }
        let shown = gigs::iso(c.day);
        let next: Vec<Gig> = self.lib.next_gigs(&gigs::iso(c.today), 6 + today.len()).into_iter().filter(|g| g.date != shown).take(5).collect();
        if next.is_empty() {
            return;
        }
        ui.add_space(20.0);
        ui.label(RichText::new(tr("A seguir")).size(13.5).color(DARK_LABEL));
        ui.add_space(6.0);
        for g in &next {
            let Some(d) = gigs::parse(&g.date) else { continue };
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::click());
            ui.painter().rect_filled(r.shrink2(vec2(0.0, 1.5)), CornerRadius::same(5), anim::mix(LIST_ROW, SEGMENTED_TRACK, anim::hover(ui, &resp)));
            draw_kind_icon(ui.painter(), g.kind, pos2(r.left() + 22.0, r.center().y), 20.0, kind_color(g.kind));
            let w = r.width() - 54.0;
            let name = match gig_band(g) {
                Some(b) => format!("{} · {b}", gig_title(g)),
                None => gig_title(g),
            };
            let t = line(ui, &name, FontId::proportional(15.0), LIST_TEXT, w);
            put(ui, t, pos2(r.left() + 44.0, r.center().y - 9.5));
            let when = if g.time.is_empty() { day_name(d) } else { format!("{} · {}", day_name(d), g.time) };
            let t = line(ui, &when, FontId::proportional(12.5), LIST_SUB, w);
            put(ui, t, pos2(r.left() + 44.0, r.center().y + 10.0));
            if resp.clicked() {
                acts.push(Act::Day(d));
            }
        }
    }

    fn event_card(&self, ui: &mut Ui, g: &Gig, acts: &mut Vec<Act>) {
        Frame::NONE.fill(LIST_ROW).corner_radius(CornerRadius::same(7)).inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
            let w = ui.available_width();
            // the whole top opens the form
            let mut about = vec![kind_name(g.kind).to_string()];
            about.extend([g.time.trim(), g.place.trim()].into_iter().filter(|s| !s.is_empty()).map(String::from));
            let band = gig_band(g);
            let (r, resp) = ui.allocate_exact_size(vec2(w, if band.is_some() { 66.0 } else { 46.0 }), Sense::click());
            let over = anim::hover(ui, &resp);
            draw_kind_icon(ui.painter(), g.kind, pos2(r.left() + 14.0, r.center().y), 26.0, kind_color(g.kind));
            let t = line(ui, &gig_title(g), bold(17.0), LIST_TEXT, w - 74.0);
            put(ui, t, pos2(r.left() + 38.0, r.top() + 12.5));
            if let Some(b) = band {
                let t = line(ui, b, FontId::proportional(14.5), SECONDARY, w - 74.0);
                put(ui, t, pos2(r.left() + 38.0, r.top() + 33.5));
            }
            let t = line(ui, &about.join(" · "), FontId::proportional(13.5), LIST_SUB, w - 74.0);
            put(ui, t, pos2(r.left() + 38.0, r.bottom() - 11.5));
            draw_icon(ui.painter(), Icon::Edit, pos2(r.right() - 14.0, r.center().y), anim::mix(SEARCH_FG, APP_COLOR, over));
            if resp.on_hover_text(tr("Editar evento")).clicked() {
                acts.push(Act::Edit(g.clone()));
            }
            if !g.notes.trim().is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new(g.notes.trim()).size(14.0).color(SEARCH_FG));
            }
            let Some(si) = g.set.as_deref().and_then(|n| self.lib.set_named(n)) else {
                ui.add_space(8.0);
                let choose = egui::Button::new(RichText::new(tr("Escolher alinhamento")).size(15.0)).min_size(vec2(w, 38.0));
                if ui.vertical_centered_justified(|ui| ui.add(choose).clicked()).inner {
                    let mut g = g.clone();
                    g.set = None;
                    acts.push(Act::Edit(g));
                }
                return;
            };
            let set = &self.lib.sets[si];
            ui.add_space(8.0);
            let (r, _) = ui.allocate_exact_size(vec2(w, 44.0), Sense::hover());
            ui.painter().line_segment([r.left_top(), r.right_top()], Stroke::new(1.0_f32, SEGMENTED_TRACK));
            let mut count = if set.songs.len() == 1 { tr("1 música").to_string() } else { crate::tf!("{n} músicas", n = set.songs.len()) };
            let (secs, _) = self.lib.set_duration(si);
            if secs > 0 {
                count += &format!(" · {}", song::format_duration(secs));
            }
            let t = line(ui, &set.name, FontId::proportional(15.0), LIST_TEXT, w - 104.0);
            put(ui, t, pos2(r.left(), r.center().y - 8.0));
            let t = line(ui, &count, FontId::proportional(12.5), LIST_SUB, w - 104.0);
            put(ui, t, pos2(r.left(), r.center().y + 11.0));
            let b = Rect::from_min_max(pos2(r.right() - 96.0, r.center().y - 16.0), pos2(r.right(), r.center().y + 18.0));
            let empty = set.songs.is_empty();
            let label = if empty { tr("Músicas") } else { tr("Tocar") };
            let resp = ui.interact(b, ui.id().with("play"), Sense::click());
            ui.painter().rect_filled(b, CornerRadius::same(5), anim::mix(APP_COLOR, Color32::WHITE, 0.2 * anim::hover(ui, &resp)));
            let t = line(ui, label, FontId::proportional(15.0), ON_ACCENT, 90.0);
            let x = b.center().x - t.size().x / 2.0;
            put(ui, t, pos2(x, b.center().y));
            if resp.clicked() {
                acts.push(if empty { Act::Songs(si) } else { Act::Play(si, 0) });
            }
            ui.add_space(4.0);
            for (i, id) in set.songs.iter().enumerate() {
                let Some(s) = self.lib.song(*id) else { continue };
                let m = song::parse(&s.text).meta;
                let (r, resp) = ui.allocate_exact_size(vec2(w, 34.0), Sense::click());
                ui.painter().rect_filled(r.expand2(vec2(6.0, 0.0)), CornerRadius::same(5), anim::mix(LIST_ROW, SEGMENTED_TRACK, anim::hover(ui, &resp)));
                ui.painter().text(pos2(r.left() + 20.0, r.center().y), Align2::RIGHT_CENTER, (i + 1).to_string(), FontId::proportional(13.0), LIST_SUB);
                // the key it has in this set
                let shift = set.keys.get(id).copied().unwrap_or(s.transpose);
                let mut right = 0.0;
                if let Some(k) = m.tone() {
                    let k = song::transpose_key(k, shift, self.lib.settings.enharmonic);
                    let t = line(ui, &k, bold(14.0), SECONDARY, 60.0);
                    right = t.size().x + 10.0;
                    let x = r.right() - t.size().x;
                    put(ui, t, pos2(x, r.center().y));
                }
                let t = line(ui, &m.title, FontId::proportional(15.0), LIST_TEXT, w - 30.0 - right);
                put(ui, t, pos2(r.left() + 30.0, r.center().y));
                if resp.clicked() {
                    acts.push(Act::Play(si, i));
                }
            }
        });
    }

    fn calendar_form(&mut self, ui: &mut Ui, now: f64) {
        let today = self.calendar.today;
        let Some(d) = &mut self.calendar.edit else { return };
        let lib = &self.lib;
        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            for k in GigKind::ALL {
                if kind_chip(ui, k, d.gig.kind == k) {
                    d.gig.kind = k;
                }
            }
        });
        field_label(ui, tr("Nome"));
        ui.add(field(&mut d.gig.title).hint_text(kind_name(d.gig.kind)).desired_width(f32::INFINITY));

        let day = gigs::parse(&d.gig.date).unwrap_or(today);
        ui.add_space(8.0);
        if menu_row(ui, tr("Dia"), &format!("{} {}", day_name(day), day.year())).clicked() {
            d.days_open = !d.days_open;
        }
        if d.days_open {
            ui.add_space(4.0);
            ui.push_id("choose day", |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                if let Some(n) = small_month(ui, &mut d.month, day, today) {
                    d.gig.date = gigs::iso(n);
                    d.days_open = false;
                }
            });
        }
        let half = (ui.available_width() - 14.0) / 2.0;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            ui.vertical(|ui| {
                ui.set_width(half * 0.7);
                field_label(ui, tr("Hora"));
                if ui.add(field(&mut d.gig.time).hint_text("21:30").desired_width(f32::INFINITY)).changed() {
                    d.bad_time = false;
                }
            });
            ui.vertical(|ui| {
                ui.set_width(half * 1.3);
                field_label(ui, tr("Local"));
                ui.add(field(&mut d.gig.place).desired_width(f32::INFINITY));
            });
        });
        if d.bad_time {
            ui.label(RichText::new(tr("Escreva a hora assim: 21:30")).size(14.0).color(DANGER));
        }

        ui.add_space(8.0);
        let band = d.gig.band.trim();
        if menu_row(ui, tr("Banda / artista"), if band.is_empty() { tr("Nenhum") } else { band }).clicked() {
            d.bands = if d.bands.is_some() { None } else { Some(lib.gig_bands()) };
            d.typed = false;
        }
        if let Some(bands) = &d.bands {
            let mut done = false;
            ui.add_space(2.0);
            if ui.add(field(&mut d.gig.band).hint_text(tr("Procurar ou escrever outro nome")).desired_width(f32::INFINITY)).changed() {
                d.typed = true;
            }
            let now = d.gig.band.trim().to_lowercase();
            if !d.typed && pick_row(ui, tr("Nenhum"), now.is_empty()) {
                (d.gig.band, done) = (String::new(), true);
            }
            ScrollArea::vertical().id_salt("bands").max_height(260.0).show(ui, |ui| {
                for b in bands.iter().filter(|b| !d.typed || b.to_lowercase().contains(&now)) {
                    if pick_row(ui, b, b.to_lowercase() == now) {
                        (d.gig.band, done) = (b.clone(), true);
                    }
                }
            });
            if done {
                d.bands = None;
            }
        }
        let linked = d.gig.set.clone().filter(|n| lib.set_named(n).is_some());
        let value = if d.new_set { tr("Novo alinhamento").to_string() } else { linked.clone().unwrap_or_else(|| tr("Nenhum").into()) };
        if menu_row(ui, tr("Alinhamento"), &value).clicked() {
            d.sets_open = !d.sets_open;
        }
        if d.sets_open {
            let mut done = false;
            if pick_row(ui, tr("Nenhum"), linked.is_none() && !d.new_set) {
                (d.gig.set, d.new_set, done) = (None, false, true);
            }
            if pick_row(ui, tr("+ Novo alinhamento"), d.new_set) {
                (d.gig.set, d.new_set, done) = (None, true, true);
            }
            ScrollArea::vertical().id_salt("sets").max_height(260.0).show(ui, |ui| {
                // the ones of the event's band first
                for (band, n) in &lib.gig_sets(d.gig.band.trim(), lib.settings.sets_by_band) {
                    if let Some(b) = band {
                        field_label(ui, super::band_name(b));
                    }
                    if pick_row(ui, n, !d.new_set && linked.as_ref() == Some(n)) {
                        (d.gig.set, d.new_set, done) = (Some(n.clone()), false, true);
                    }
                }
            });
            if done {
                d.sets_open = false;
            }
        }
        field_label(ui, tr("Notas"));
        ui.add(egui::TextEdit::multiline(&mut d.gig.notes).hint_text(tr("Notas (ex.: hora de chegada, quem leva o quê)")).desired_rows(3).desired_width(f32::INFINITY).margin(Margin::symmetric(10, 6)));

        ui.add_space(16.0);
        let (mut save, mut songs, mut cancel, mut delete) = (false, false, false, false);
        let known = !d.was.uid.is_empty() || d.was.set.is_some();
        // the question takes the buttons' place, so it is never below the edge
        if !d.ask_delete {
            ui.horizontal_wrapped(|ui| {
                let b = |text: &str, col: Color32| egui::Button::new(RichText::new(text).color(col).size(16.0)).min_size(vec2(0.0, 40.0));
                save = primary_button(ui, tr("Guardar"), APP_COLOR);
                if d.new_set || d.gig.set.is_some() {
                    songs = ui.add(b(tr("Guardar e escolher músicas"), MENUBAR_FG)).clicked();
                }
                cancel = ui.add(b(tr("Cancelar"), MENUBAR_FG)).clicked();
                if known && ui.add(b(tr("Apagar"), DANGER)).clicked() {
                    d.ask_delete = true;
                }
            });
        } else {
            ui.label(RichText::new(tr("Apagar este evento? O alinhamento e as músicas ficam guardados.")).size(15.0));
            ui.horizontal(|ui| {
                delete = primary_button(ui, tr("Apagar evento"), DANGER);
                if ui.add(egui::Button::new(RichText::new(tr("Manter")).size(16.0)).min_size(vec2(90.0, 40.0))).clicked() {
                    d.ask_delete = false;
                }
            });
        }
        if delete {
            self.calendar_delete(now);
        } else if cancel {
            self.calendar.edit = None;
        } else if save || songs {
            if let Some(uid) = self.calendar_save(now) {
                let set = self.lib.gigs.iter().find(|g| g.uid == uid).and_then(|g| g.set.clone());
                if let Some(si) = set.filter(|_| songs).and_then(|n| self.lib.set_named(&n)) {
                    self.calendar_do(Act::Songs(si), now);
                }
            }
        }
    }

    /// Keep what the form says; None (and the form stays) when the time makes no sense.
    fn calendar_save(&mut self, now: f64) -> Option<String> {
        let mut d = self.calendar.edit.take()?;
        let Some(time) = gigs::tidy_time(&d.gig.time) else {
            d.bad_time = true;
            self.calendar.edit = Some(d);
            return None;
        };
        let mut gig = d.gig;
        gig.time = time;
        gig.title = gig.title.trim().to_string();
        gig.place = gig.place.trim().to_string();
        // written as the library has it, whatever the capitals typed
        let band = gig.band.trim().to_string();
        gig.band = if band == d.was.band { band } else { self.lib.gig_bands().into_iter().find(|b| b.to_lowercase() == band.to_lowercase()).unwrap_or(band) };
        let day = gigs::parse(&gig.date).unwrap_or(self.calendar.today);
        if d.new_set {
            let name = if gig.title.is_empty() { format!("{} {}", kind_name(gig.kind), gig.date) } else { gig.title.clone() };
            let si = self.lib.push_set(&name, false, Vec::new());
            gig.set = Some(self.lib.sets[si].name.clone());
            if self.lib.sets.iter().any(|s| s.folder && s.name == gig.band) {
                self.lib.sets[si].parent = Some(gig.band.clone());
            }
        }
        // a set with a date of its own follows the event it was shown as
        if let Some(si) = d.was.set.as_deref().and_then(|n| self.lib.set_named(n)) {
            let set = &mut self.lib.sets[si];
            if set.date == d.was.date {
                set.date = if gig.set == d.was.set { gig.date.clone() } else { String::new() };
            }
        }
        let uid = self.lib.put_gig(gig);
        self.dirty = true;
        self.calendar.day = day;
        self.calendar.month = gigs::month_step(day, 0);
        self.toast(tr("Guardado no calendário"), now);
        Some(uid)
    }

    fn calendar_delete(&mut self, now: f64) {
        let Some(d) = self.calendar.edit.take() else { return };
        self.lib.remove_gig(&d.was.uid);
        // or the date of the set would show it again
        if let Some(si) = d.was.set.as_deref().and_then(|n| self.lib.set_named(n)) {
            if self.lib.sets[si].date == d.was.date {
                self.lib.sets[si].date.clear();
            }
        }
        self.dirty = true;
        self.toast(tr("Evento apagado"), now);
    }
}
