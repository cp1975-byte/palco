//! Says when there is a newer Palco. Once a day the app reads the list of releases on GitHub
//! (nothing about the person or the songs is sent); the web version is told by the browser.
//! It only tells: installing stays in the hands of whoever uses it.
use super::*;

#[cfg(not(target_arch = "wasm32"))]
const LIST: &str = "https://api.github.com/repos/cp1975-byte/palco/releases?per_page=15";
#[cfg(not(target_arch = "wasm32"))]
const DAY: u64 = 86_400;

/// How the file for this kind of device ends.
#[cfg(not(target_arch = "wasm32"))]
const FILE: &str = if cfg!(target_os = "android") {
    ".apk"
} else if cfg!(target_os = "ios") {
    ".ipa"
} else if cfg!(target_os = "macos") {
    ".dmg"
} else if cfg!(windows) {
    "-setup.exe"
} else {
    ".AppImage"
};

#[derive(Default)]
pub(super) struct Updates {
    /// the newest version, or why it could not be read
    #[cfg(not(target_arch = "wasm32"))]
    rx: Option<std::sync::mpsc::Receiver<Result<Option<String>, String>>>,
    /// asked for in About: the answer is shown there
    #[cfg(not(target_arch = "wasm32"))]
    asked: bool,
    #[cfg(not(target_arch = "wasm32"))]
    answer: String,
    /// web version: "later" was chosen
    #[cfg(target_arch = "wasm32")]
    later: bool,
}

fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut n = version.trim().trim_start_matches('v').split('.').map(|p| p.parse().ok());
    let all = [n.next()??, n.next()??, n.next()??];
    n.next().is_none().then_some(all)
}

fn newer(version: &str, than: &str) -> bool {
    matches!((numbers(version), numbers(than)), (Some(a), Some(b)) if a > b)
}

/// The newest finished release that has a file for this kind of device.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn newest(list: &str, file: &str) -> Option<String> {
    let all: serde_json::Value = serde_json::from_str(list).ok()?;
    let has_file = |r: &serde_json::Value| r["assets"].as_array().is_some_and(|a| a.iter().any(|f| f["name"].as_str().is_some_and(|n| n.ends_with(file))));
    all.as_array()?
        .iter()
        .filter(|r| r["draft"] != true && r["prerelease"] != true && has_file(r))
        .filter_map(|r| Some((numbers(r["tag_name"].as_str()?)?, r["tag_name"].as_str()?)))
        .max()
        .map(|(n, _)| format!("{}.{}.{}", n[0], n[1], n[2]))
}

#[cfg(not(target_arch = "wasm32"))]
fn read_list() -> Result<Option<String>, String> {
    use std::io::Read;
    // (another address, for checks)
    let url = std::env::var("PALCO_UPDATES").unwrap_or_else(|_| LIST.into());
    let agent = ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(20)).user_agent(concat!("Palco/", env!("CARGO_PKG_VERSION"))).build();
    let answer = agent.get(&url).set("Accept", "application/vnd.github+json").call().map_err(|_| tr("Não foi possível saber: sem ligação à internet?").to_string())?;
    let mut list = String::new();
    answer.into_reader().take(4 << 20).read_to_string(&mut list).map_err(|e| e.to_string())?;
    Ok(newest(&list, FILE))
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
                    if super::panels::primary_button(ui, yes, SECONDARY) {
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
        if let Some(r) = self.updates.rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.updates.rx = None;
            self.updates.answer = match r {
                Ok(v) => {
                    self.lib.settings.update_found = v.unwrap_or_default();
                    self.dirty = true;
                    if newer(&self.lib.settings.update_found, env!("CARGO_PKG_VERSION")) { String::new() } else { tr("Tem a versão mais recente.").into() }
                }
                Err(e) => e,
            };
        }
        if self.shot_mode || !self.lib.settings.update_tell {
            return;
        }
        // a few seconds after opening, and then once a day
        let today = library::unix_now();
        if now <= 5.0 {
            // (nothing else may happen on the screen until then)
            ctx.request_repaint_after(std::time::Duration::from_millis(5100));
        }
        if now > 5.0 && self.updates.rx.is_none() && today.abs_diff(self.lib.settings.update_last) >= DAY {
            self.look_for_update(ctx);
        }
        let found = self.lib.settings.update_found.clone();
        if !newer(&found, env!("CARGO_PKG_VERSION")) || found == self.lib.settings.update_seen || !self.quiet_moment() {
            return;
        }
        let mut text = crate::tf!("Há uma versão nova do Palco: {found}.");
        if cfg!(target_os = "ios") {
            text = format!("{text} {}", tr("Instala-se com o computador, como da primeira vez, sem apagar a app: as músicas ficam."));
        }
        if let Some(yes) = self.notice(ctx, "update", &text, tr("Ver e descarregar"), tr("Agora não")) {
            if yes {
                self.open_release(ctx, &found);
            }
            // (it stays in About)
            self.lib.settings.update_seen = found;
            self.dirty = true;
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
            let _ = tx.send(read_list());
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
        if newer(&found, env!("CARGO_PKG_VERSION")) {
            ui.label(crate::tf!("Há uma versão nova do Palco: {found}."));
            if super::panels::primary_button(ui, tr("Ver e descarregar"), APP_COLOR) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(newer("0.12.1", "0.12.0") && newer("0.13.0", "0.12.9") && newer("0.12.10", "0.12.9") && newer("v1.0.0", "0.99.0"));
        assert!(!newer("0.12.0", "0.12.0") && !newer("0.11.9", "0.12.0") && !newer("", "0.12.0") && !newer("models-1", "0.12.0") && !newer("1.0.0.1", "0.12.0"));
    }

    #[test]
    fn only_with_a_file_for_this_device() {
        let list = r#"[
            {"tag_name":"v0.14.0","draft":false,"prerelease":true,"assets":[{"name":"palco-0.14.0.apk"}]},
            {"tag_name":"v0.13.0","draft":false,"prerelease":false,"assets":[{"name":"Palco-0.13.0-mac.dmg"}]},
            {"tag_name":"models-1","draft":false,"prerelease":false,"assets":[{"name":"x.apk"}]},
            {"tag_name":"v0.9.0","draft":false,"prerelease":false,"assets":[{"name":"palco-0.9.0.apk"}]},
            {"tag_name":"v0.12.1","draft":false,"prerelease":false,"assets":[{"name":"palco-0.12.1.apk"},{"name":"Palco-0.12.1-mac.dmg"}]}]"#;
        assert_eq!(newest(list, ".apk").as_deref(), Some("0.12.1"));
        assert_eq!(newest(list, ".dmg").as_deref(), Some("0.13.0"));
        assert_eq!(newest(list, ".ipa"), None);
        assert_eq!(newest("<html>", ".apk"), None);
    }
}
