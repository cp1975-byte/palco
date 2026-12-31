//! The calendar of concerts and rehearsals: each one is on a day and may have a
//! set list.

use crate::library::Library;
use chrono::{Datelike, Days, Months, NaiveDate};
use serde::{Deserialize, Serialize};

/// What a day is for. Written by name in the library file; a name from a newer
/// version is read as `Other`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum GigKind {
    #[default]
    Concert,
    Rehearsal,
    Festival,
    Party,
    Church,
    Lesson,
    Recording,
    Other,
}

impl GigKind {
    pub const ALL: [GigKind; 8] = [
        GigKind::Concert,
        GigKind::Rehearsal,
        GigKind::Festival,
        GigKind::Party,
        GigKind::Church,
        GigKind::Lesson,
        GigKind::Recording,
        GigKind::Other,
    ];

    fn id(self) -> &'static str {
        match self {
            GigKind::Concert => "concert",
            GigKind::Rehearsal => "rehearsal",
            GigKind::Festival => "festival",
            GigKind::Party => "party",
            GigKind::Church => "church",
            GigKind::Lesson => "lesson",
            GigKind::Recording => "recording",
            GigKind::Other => "other",
        }
    }
}

impl From<String> for GigKind {
    fn from(s: String) -> Self {
        GigKind::ALL.into_iter().find(|k| k.id() == s).unwrap_or(GigKind::Other)
    }
}

impl From<GigKind> for String {
    fn from(k: GigKind) -> String {
        k.id().to_string()
    }
}

/// One concert, rehearsal... in the calendar.
#[derive(Clone, Serialize, Deserialize, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Gig {
    /// The same on every device.
    pub uid: String,
    pub title: String,
    /// "AAAA-MM-DD"
    pub date: String,
    /// "HH:MM", or empty when no time was given.
    pub time: String,
    pub place: String,
    /// The band or artist to play with, or empty.
    pub band: String,
    pub kind: GigKind,
    /// Name of the set to play.
    pub set: Option<String>,
    pub notes: String,
}

pub fn iso(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

pub fn parse(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok()
}

/// "9", "930", "21h", "21h30", "21:30" -> "21:30". None when it is no time.
pub fn tidy_time(s: &str) -> Option<String> {
    let s = s.trim().to_lowercase();
    if s.is_empty() {
        return Some(String::new());
    }
    let parts: Vec<&str> = s.split([':', 'h', '.', ' ']).filter(|p| !p.is_empty()).collect();
    let num = |p: &str| if p.len() <= 2 && p.bytes().all(|b| b.is_ascii_digit()) { p.parse::<u32>().ok() } else { None };
    let (h, m) = match parts[..] {
        [one] if one.len() <= 2 => (num(one)?, 0),
        [one] if one.len() <= 4 && one.is_ascii() => (num(&one[..one.len() - 2])?, num(&one[one.len() - 2..])?),
        [h, m] => (num(h)?, num(m)?),
        _ => return None,
    };
    (h < 24 && m < 60).then(|| format!("{h:02}:{m:02}"))
}

/// First day of the month `by` months away.
pub fn month_step(first: NaiveDate, by: i32) -> NaiveDate {
    let first = first.with_day(1).unwrap_or(first);
    let n = Months::new(by.unsigned_abs());
    if by < 0 { first.checked_sub_months(n) } else { first.checked_add_months(n) }.unwrap_or(first)
}

/// The weeks shown for a month, Monday first, with the days of the months
/// around that fill the first and the last.
pub fn month_grid(first: NaiveDate) -> Vec<[NaiveDate; 7]> {
    let first = first.with_day(1).unwrap_or(first);
    let next = month_step(first, 1);
    let mut day = first - Days::new(first.weekday().num_days_from_monday() as u64);
    let mut weeks = Vec::new();
    while day < next {
        weeks.push(std::array::from_fn(|i| day + Days::new(i as u64)));
        day = day + Days::new(7);
    }
    weeks
}

impl Library {
    /// What is on a day, by time. A set that only has a date of its own counts
    /// too: it is shown as a concert not yet in the calendar (empty `uid`).
    pub fn day_gigs(&self, date: &str) -> Vec<Gig> {
        let mut v: Vec<Gig> = self.gigs.iter().filter(|g| g.date == date).cloned().collect();
        for s in self.sets.iter().filter(|s| !s.folder && s.date == date) {
            if !v.iter().any(|g| g.set.as_deref() == Some(s.name.as_str())) {
                v.push(Gig { title: s.name.clone(), date: date.into(), set: Some(s.name.clone()), ..Default::default() });
            }
        }
        // the ones with no time go last
        v.sort_by_key(|g| (g.time.is_empty(), g.time.clone()));
        v
    }

    /// What comes from `today` on, at most `max`.
    pub fn next_gigs(&self, today: &str, max: usize) -> Vec<Gig> {
        let mut days: Vec<&str> = self.gigs.iter().map(|g| g.date.as_str()).chain(self.sets.iter().filter(|s| !s.folder).map(|s| s.date.as_str())).filter(|d| parse(d).is_some() && *d >= today).collect();
        days.sort();
        days.dedup();
        let mut out = Vec::new();
        for d in days {
            out.extend(self.day_gigs(d));
            if out.len() >= max {
                break;
            }
        }
        out.truncate(max);
        out
    }

    /// Keep a gig: a new one gets its `uid`, a known one is replaced.
    pub fn put_gig(&mut self, mut gig: Gig) -> String {
        if gig.uid.is_empty() {
            gig.uid = crate::sync::new_uid();
        }
        let uid = gig.uid.clone();
        match self.gigs.iter_mut().find(|g| g.uid == uid) {
            Some(g) => *g = gig,
            None => self.gigs.push(gig),
        }
        uid
    }

    pub fn remove_gig(&mut self, uid: &str) {
        self.gigs.retain(|g| g.uid != uid);
    }

    pub fn set_named(&self, name: &str) -> Option<usize> {
        self.sets.iter().position(|s| !s.folder && s.name == name)
    }

    /// Who an event may be with: the folders and the names already in the
    /// calendar first, then the artists of the songs. Each name once.
    pub fn gig_bands(&self) -> Vec<String> {
        let mut own: Vec<String> = self.sets.iter().filter(|s| s.folder).map(|s| &s.name).chain(self.gigs.iter().map(|g| &g.band)).map(|n| n.trim().to_string()).collect();
        own.sort_by_key(|n| n.to_lowercase());
        let mut seen = std::collections::HashSet::new();
        own.into_iter().chain(self.groups().artists.into_iter().map(|a| a.0)).filter(|n| !n.is_empty() && seen.insert(n.to_lowercase())).collect()
    }

    /// The sets an event with `band` may have, that band's first. The first set
    /// of each part comes with the part's heading ("" is no band).
    pub fn gig_sets(&self, band: &str, split: bool) -> Vec<(Option<String>, String)> {
        let all: Vec<usize> = (0..self.sets.len()).filter(|i| !self.sets[*i].folder).collect();
        let mut parts = if split || !band.is_empty() { self.sets_by_band() } else { Vec::new() };
        let mine = parts.iter().position(|(b, _)| !band.is_empty() && b.to_lowercase() == band.to_lowercase());
        if let Some(i) = mine {
            parts[..=i].rotate_right(1);
        }
        if !split {
            if mine.is_none() {
                return all.into_iter().map(|i| (None, self.sets[i].name.clone())).collect();
            }
            parts.truncate(1);
            let rest = all.into_iter().filter(|i| !parts[0].1.contains(i)).collect();
            parts.push((crate::i18n::tr("Outros alinhamentos").into(), rest));
        }
        let heads = parts.into_iter().flat_map(|(b, of)| of.into_iter().enumerate().map(move |(k, i)| ((k == 0).then(|| b.clone()), i)));
        heads.map(|(b, i)| (b, self.sets[i].name.clone())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::SongSet;

    fn day(s: &str) -> NaiveDate {
        parse(s).unwrap()
    }

    #[test]
    fn months() {
        // February 2027 starts on a Monday and has four exact weeks
        let g = month_grid(day("2027-02-10"));
        assert_eq!(g.len(), 4);
        assert_eq!((iso(g[0][0]), iso(g[3][6])), ("2027-02-01".into(), "2027-02-28".into()));
        // August 2026 starts on a Saturday: six weeks
        let g = month_grid(day("2026-08-01"));
        assert_eq!(g.len(), 6);
        assert_eq!((iso(g[0][0]), iso(g[5][6])), ("2026-07-27".into(), "2026-09-06".into()));
        assert_eq!(iso(month_step(day("2026-12-31"), 1)), "2027-01-01");
        assert_eq!(iso(month_step(day("2026-03-31"), -1)), "2026-02-01");
        assert!(parse("2026-02-30").is_none() && parse("ontem").is_none());
    }

    #[test]
    fn times() {
        for (a, b) in [("21:30", "21:30"), ("21h30", "21:30"), ("21h", "21:00"), ("9", "09:00"), ("930", "09:30"), ("2130", "21:30"), (" ", "")] {
            assert_eq!(tidy_time(a).as_deref(), Some(b), "{a}");
        }
        for bad in ["25:00", "21:75", "à noite", "1:2:3", "ç1ã"] {
            assert_eq!(tidy_time(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_day_in_order_and_with_dated_sets() {
        let mut lib = Library::default();
        for n in ["Baile", "Arraial"] {
            let mut s = SongSet::new(n);
            s.date = "2027-01-09".into();
            lib.sets.push(s);
        }
        let g = |t: &str, h: &str, d: &str, s: Option<&str>| Gig { title: t.into(), time: h.into(), date: d.into(), set: s.map(Into::into), ..Default::default() };
        lib.put_gig(g("Noite", "22:00", "2027-01-09", Some("Baile")));
        let uid = lib.put_gig(g("Som", "18:00", "2027-01-09", None));
        lib.put_gig(g("Antes", "", "2027-01-02", None));
        let names = |v: Vec<Gig>| v.into_iter().map(|g| g.title).collect::<Vec<_>>();
        assert_eq!(names(lib.day_gigs("2027-01-09")), ["Som", "Noite", "Arraial"]);
        assert_eq!(names(lib.next_gigs("2027-01-03", 2)), ["Som", "Noite"]);
        assert_eq!(names(lib.next_gigs("2027-01-01", 9)), ["Antes", "Som", "Noite", "Arraial"]);
        let mut again = lib.gigs.iter().find(|g| g.uid == uid).unwrap().clone();
        again.title = "Teste de som".into();
        lib.put_gig(again);
        assert_eq!(lib.gigs.len(), 3);
        lib.remove_gig(&uid);
        assert_eq!(names(lib.day_gigs("2027-01-09")), ["Noite", "Arraial"]);
    }

    #[test]
    fn follows_the_set_when_renamed_or_removed() {
        let mut lib = Library::default();
        lib.sets.push(SongSet::new("Verão"));
        lib.put_gig(Gig { date: "2027-07-01".into(), set: Some("Verão".into()), ..Default::default() });
        lib.rename_set(0, "Verão 2027".into());
        assert_eq!(lib.gigs[0].set.as_deref(), Some("Verão 2027"));
        lib.remove_set(0);
        assert_eq!(lib.gigs[0].set, None);
    }

    #[test]
    fn the_band_of_an_event() {
        let mut lib = Library::default();
        let a = lib.add_song("{title: A}\n{artist: Xutos}\nla".into());
        let b = lib.add_song("{title: B}\n{artist: os quatro}\nla".into());
        let mut folder = SongSet::new_folder("Os Quatro");
        folder.songs = vec![a];
        lib.sets.push(folder);
        for (n, songs, parent) in [("Zero", vec![], None), ("Baile", vec![a], Some("Os Quatro")), ("Rock", vec![b], Some("Xutos"))] {
            lib.sets.push(SongSet { name: n.into(), songs, parent: parent.map(Into::into), ..Default::default() });
        }
        lib.put_gig(Gig { band: "Trio Novo".into(), ..Default::default() });
        lib.put_gig(Gig { band: "os quatro".into(), ..Default::default() });
        // each once, whatever the capitals
        assert_eq!(lib.gig_bands(), ["Os Quatro", "Trio Novo", "Xutos"]);

        let names = |band: &str, split| lib.gig_sets(band, split).into_iter().map(|(h, n)| format!("{}{n}", h.map(|h| format!("[{h}]")).unwrap_or_default())).collect::<Vec<_>>();
        assert_eq!(names("", false), ["Zero", "Baile", "Rock"]);
        assert_eq!(names("Trio Novo", false), ["Zero", "Baile", "Rock"]);
        let others = format!("[{}]Zero", crate::i18n::tr("Outros alinhamentos"));
        assert_eq!(names("xutos", false), ["[Xutos]Rock", &others, "Baile"]);
        assert_eq!(names("xutos", true), ["[Xutos]Rock", "[Os Quatro]Baile", "[]Zero"]);

        // a renamed folder takes its events along
        lib.rename_set(0, "Os Cinco".into());
        assert_eq!(lib.gigs[1].band, "Os Cinco");
        assert_eq!(lib.gigs[0].band, "Trio Novo");
        // and what an older version wrote has no band
        assert_eq!(serde_json::from_str::<Gig>(r#"{"uid":"a","title":"Festa"}"#).unwrap().band, "");
    }

    #[test]
    fn old_and_newer_files_are_read() {
        let lib: Library = serde_json::from_str(r#"{"songs":[],"sets":[]}"#).unwrap();
        assert!(lib.gigs.is_empty());
        let lib: Library = serde_json::from_str(r#"{"gigs":[{"uid":"a","kind":"circus"},{"uid":"b","kind":"rehearsal"}]}"#).unwrap();
        assert_eq!((lib.gigs[0].kind, lib.gigs[1].kind), (GigKind::Other, GigKind::Rehearsal));
        assert!(serde_json::to_string(&lib).unwrap().contains(r#""kind":"rehearsal""#));
    }
}
