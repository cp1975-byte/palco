//! Says when there is a newer Palco, and installs it when asked to. Once a day the app reads the
//! list of releases on GitHub (nothing about the person or the songs is sent); the web version
//! is told by the browser. The downloading and installing is in `renew.rs`.
use super::*;
#[cfg(not(target_arch = "wasm32"))]
use crate::renew::{self, newer, VERSION};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{atomic::{AtomicBool, AtomicU32, Ordering}, mpsc::Receiver, Arc};

#[cfg(not(target_arch = "wasm32"))]
const DAY: u64 = 86_400;

#[cfg(not(target_arch = "wasm32"))]
struct Download {
    rx: Receiver<Result<renew::Ready, String>>,
    /// thousandths
    done: Arc<AtomicU32>,
    cancel: Arc<AtomicBool>,
}

#[derive(Default)]
pub(super) struct Updates {
    /// the newest version, or why it could not be read
    #[cfg(not(target_arch = "wasm32"))]
    rx: Option<Receiver<Result<Option<String>, String>>>,
    /// asked for in About: the answer is shown there
    #[cfg(not(target_arch = "wasm32"))]
    asked: bool,
    #[cfg(not(target_arch = "wasm32"))]
    answer: String,
    #[cfg(not(target_arch = "wasm32"))]
    download: Option<Download>,
    #[cfg(not(target_arch = "wasm32"))]
    ready: Option<renew::Ready>,
    /// why the last try failed
    #[cfg(not(target_arch = "wasm32"))]
    failed: String,
    /// "later" was chosen
    later: bool,
}

impl PalcoApp {
    /// A strip at the top with a question: yes, no, or not answered yet.
    pub(super) fn notice(&mut self, ctx: &egui::Context, id: &str, text: &str, yes: &str, no: &str) -> Option<bool> {
        let safe = safe_rect(ctx);
        let w = (safe.width() - 24.0).min(460.0);
        let mut answer = None;
        egui::Area::new(egui::Id::new(id)).order(egui::Order::Foreground).fixed_pos(egui::pos2(safe.center().x - w / 2.0, safe.top() + 8.0)).show(ctx, |ui| {
            egui::Frame::new().fill(MENU_DARK_BG).stroke(egui::Stroke::new(1.0_f32, APP_COLOR)).corner_radius(10).inner_margin(12).show(ui, |ui| {
                ui.set_width(w - 24.0);
                ui.label(RichText::new(text).size(14.0).color(LIST_TEXT));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if !yes.is_empty() && super::panels::primary_button(ui, yes, SECONDARY) {
                        answer = Some(true);
                    }
                    if ui.button(no).clicked() {
                        answer = Some(false);
                    }
                });
            });
        });
        answer
    }

    /// Never over a song being played, a menu or another question.
    pub(super) fn quiet_moment(&self) -> bool {
        self.active_set.is_none() && !self.metro.running && self.panel.is_none() && !self.songs_open && !self.ask_language && !self.ask_manual && !self.drawing && !self.lib.settings.stage_mode
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn update_notice(&mut self, ctx: &egui::Context, _now: f64) {
        if self.updates.later || !crate::ime::new_version() || !self.quiet_moment() {
            return;
        }
        match self.notice(ctx, "update", tr("Há uma versão nova do Palco. As suas músicas ficam como estão."), tr("Atualizar agora"), tr("Mais tarde")) {
            Some(true) => {
                self.save_if_dirty();
                crate::ime::use_new_version();
                self.updates.later = true;
            }
            Some(false) => self.updates.later = true,
            None => {}
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn update_notice(&mut self, ctx: &egui::Context, now: f64) {
        self.update_answers(ctx);
        if self.shot_mode {
            return;
        }
        // a few seconds after opening, and then once a day
        if self.lib.settings.update_tell {
            let today = library::unix_now();
            if now <= 5.0 {
                // (nothing else may happen on the screen until then)
                ctx.request_repaint_after(std::time::Duration::from_millis(5100));
            }
            if now > 5.0 && self.updates.rx.is_none() && today.abs_diff(self.lib.settings.update_last) >= DAY {
                self.look_for_update(ctx);
            }
        }
        if !self.quiet_moment() || self.updates.later {
            return;
        }
        // what was asked for, step by step
        if let Some(text) = self.download_text() {
            if self.notice(ctx, "update", &text, "", tr("Cancelar")) == Some(false) {
                self.cancel_download();
            }
            return;
        }
        if self.updates.ready.is_some() {
            let (text, yes) = self.ready_text();
            match self.notice(ctx, "update", &text, yes, tr("Mais tarde")) {
                Some(true) => self.install_update(ctx),
                Some(false) => self.updates.later = true,
                None => {}
            }
            return;
        }
        if !self.updates.failed.is_empty() {
            let text = crate::tf!("Não foi possível atualizar: {}", self.updates.failed);
            if let Some(yes) = self.notice(ctx, "update", &text, tr("Ver a página"), tr("Agora não")) {
                if yes {
                    self.open_release(ctx, &self.lib.settings.update_found);
                }
                self.updates.failed.clear();
            }
            return;
        }
        let found = self.lib.settings.update_found.clone();
        if !self.lib.settings.update_tell || !newer(&found, VERSION) || found == self.lib.settings.update_seen {
            return;
        }
        let mut text = crate::tf!("Há uma versão nova do Palco: {found}.");
        if cfg!(target_os = "ios") {
            text = format!("{text} {}", tr("Instala-se com o computador, como da primeira vez, sem apagar a app: as músicas ficam."));
        }
        if let Some(yes) = self.notice(ctx, "update", &text, self.update_button(), tr("Agora não")) {
            if yes {
                self.start_update(ctx, &found);
            }
            // (it stays in About)
            self.lib.settings.update_seen = found;
            self.dirty = true;
        }
    }

    /// What the threads and the system have to say.
    #[cfg(not(target_arch = "wasm32"))]
    fn update_answers(&mut self, ctx: &egui::Context) {
        if let Some(r) = self.updates.rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.updates.rx = None;
            self.updates.answer = match r {
                Ok(v) => {
                    self.lib.settings.update_found = v.unwrap_or_default();
                    self.dirty = true;
                    if newer(&self.lib.settings.update_found, VERSION) { String::new() } else { tr("Tem a versão mais recente.").into() }
                }
                Err(e) => e,
            };
        }
        if let Some(d) = &self.updates.download {
            match d.rx.try_recv() {
                Ok(r) => {
                    self.updates.download = None;
                    match r {
                        Ok(r) => self.updates.ready = Some(r),
                        Err(e) => self.updates.failed = e,
                    }
                }
                Err(_) => ctx.request_repaint_after(std::time::Duration::from_millis(250)),
            }
        }
        #[cfg(target_os = "android")]
        if crate::ime::install_failed() {
            self.updates.failed = tr("o Android não a instalou").into();
            self.updates.later = false;
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn update_button(&self) -> &'static str {
        if renew::possible() { tr("Atualizar agora") } else { tr("Ver e descarregar") }
    }

    /// Bring it, where Palco can install it; the page of the release elsewhere.
    #[cfg(not(target_arch = "wasm32"))]
    fn start_update(&mut self, ctx: &egui::Context, version: &str) {
        if !renew::possible() {
            self.open_release(ctx, version);
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let (done, cancel) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicBool::new(false)));
        self.updates.failed.clear();
        self.updates.later = false;
        self.updates.download = Some(Download { rx, done: done.clone(), cancel: cancel.clone() });
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(renew::fetch(&done, &cancel));
            ctx.request_repaint();
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn cancel_download(&mut self) {
        if let Some(d) = self.updates.download.take() {
            d.cancel.store(true, Ordering::Relaxed);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn download_text(&self) -> Option<String> {
        let d = self.updates.download.as_ref()?;
        let (found, percent) = (&self.lib.settings.update_found, d.done.load(Ordering::Relaxed) / 10);
        Some(crate::tf!("A descarregar o Palco {found}: {percent}%"))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn ready_text(&self) -> (String, &'static str) {
        let found = self.updates.ready.as_ref().map_or("", |r| r.version.as_str());
        if cfg!(target_os = "android") {
            (crate::tf!("O Palco {found} está pronto. O Android instala-o e fecha o Palco; depois abra-o de novo."), tr("Instalar"))
        } else {
            (crate::tf!("O Palco {found} está pronto. O Palco fecha e volta a abrir já atualizado. As músicas ficam."), tr("Fechar e atualizar"))
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn install_update(&mut self, ctx: &egui::Context) {
        let Some(r) = self.updates.ready.clone() else { return };
        self.save_if_dirty();
        // (Android: when the person says no to the system, it is still ready in About)
        self.updates.later = true;
        if renew::install(r) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn look_for_update(&mut self, ctx: &egui::Context) {
        self.lib.settings.update_last = library::unix_now();
        self.dirty = true;
        let (tx, rx) = std::sync::mpsc::channel();
        self.updates.rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(renew::look().map(|f| f.map(|f| f.version)));
            ctx.request_repaint();
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn open_release(&self, ctx: &egui::Context, version: &str) {
        let url = format!("https://github.com/cp1975-byte/palco/releases/tag/v{version}");
        if !crate::ime::open_url(&url) && !self.shot_mode {
            ctx.open_url(egui::OpenUrl::new_tab(url));
        }
    }

    /// The part of About on updates.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn updates_part(&mut self, ui: &mut Ui) {
        ui.add_space(10.0);
        group_label(ui, tr("Atualizações"));
        let found = self.lib.settings.update_found.clone();
        if let Some(text) = self.download_text() {
            ui.label(text);
            if ui.button(tr("Cancelar")).clicked() {
                self.cancel_download();
            }
        } else if self.updates.ready.is_some() {
            let (text, yes) = self.ready_text();
            ui.label(text);
            if super::panels::primary_button(ui, yes, APP_COLOR) {
                self.install_update(ui.ctx());
            }
        } else if newer(&found, VERSION) {
            ui.label(crate::tf!("Há uma versão nova do Palco: {found}."));
            if !self.updates.failed.is_empty() {
                ui.label(RichText::new(crate::tf!("Não foi possível atualizar: {}", self.updates.failed)).color(DARK_LABEL));
            }
            if super::panels::primary_button(ui, self.update_button(), APP_COLOR) {
                self.start_update(ui.ctx(), &found);
            }
            if renew::possible() && ui.button(tr("Ver a página")).clicked() {
                self.open_release(ui.ctx(), &found);
            }
        } else if self.updates.rx.is_some() {
            ui.label(tr("A procurar…"));
        } else {
            if super::panels::primary_button(ui, tr("Procurar atualizações"), SECONDARY) {
                self.updates.asked = true;
                self.look_for_update(ui.ctx());
            }
            if self.updates.asked && !self.updates.answer.is_empty() {
                ui.label(RichText::new(&self.updates.answer).color(DARK_LABEL));
            }
        }
        if switch_row(ui, tr("Avisar quando houver uma versão nova"), tr("Uma vez por dia, o Palco consulta a página do projeto no GitHub. Nada seu é enviado."), &mut self.lib.settings.update_tell) {
            self.dirty = true;
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn updates_part(&mut self, _ui: &mut Ui) {}
}
