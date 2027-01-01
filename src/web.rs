//! The web version: what the browser gives (`web/palco.js`), behind the same functions as
//! the bridges of the phones (see `ime.rs`, which uses this as its `imp`).

use super::FileEvent;
use eframe::egui::{self, Event};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = palco)]
    fn pick(token: f64, kinds: &str, many: bool);
    #[wasm_bindgen(js_namespace = palco)]
    fn give(token: f64, bytes: &[u8], name: &str, mime: &str);
    #[wasm_bindgen(js_namespace = palco)]
    fn share(title: &str, text: &str);
    #[wasm_bindgen(js_namespace = palco)]
    fn awake(on: bool);
    #[wasm_bindgen(js_namespace = palco)]
    fn insets() -> Vec<f32>;
    /// (empty bytes and `at` 0: the file is gone)
    #[wasm_bindgen(js_namespace = palco)]
    fn keep(path: &str, bytes: &[u8], at: f64);
    #[wasm_bindgen(js_namespace = palco)]
    fn kept();
    #[wasm_bindgen(js_namespace = palco)]
    fn ready();
    /// a phone or tablet, where there is no Ctrl+V
    #[wasm_bindgen(js_namespace = palco)]
    fn touch() -> bool;
    #[wasm_bindgen(js_namespace = palco)]
    fn paste();
    #[wasm_bindgen(js_namespace = palco, js_name = renew)]
    pub fn use_new_version();
    #[wasm_bindgen(js_namespace = palco, js_name = fresh)]
    pub fn new_version() -> bool;
    #[wasm_bindgen(js_namespace = Math, js_name = random)]
    fn dice() -> f64;
}

static CTX: OnceLock<egui::Context> = OnceLock::new();
static FILES: Mutex<Vec<FileEvent>> = Mutex::new(Vec::new());

fn file_event(e: FileEvent) {
    if let Ok(mut q) = FILES.lock() {
        q.push(e);
    }
    if let Some(c) = CTX.get() {
        c.request_repaint();
    }
}

// ------------------------------------------------------------ called by palco.js

/// Before the start: each file kept in the browser's database.
#[wasm_bindgen]
pub fn palco_file(path: &str, bytes: Vec<u8>, at: f64) {
    crate::os::memory::restore(path, bytes, at as u64);
}

/// A chosen file, to be named in `palco_picked`. Gives its path.
#[wasm_bindgen]
pub fn palco_received(name: &str, bytes: Vec<u8>) -> String {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    // the number keeps two files with one name apart (it is taken off again)
    let n = crate::library::unix_now() * 1000 + N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) as u64 % 1000;
    let path = format!("/tmp/recebidos/{n}-{}", name.replace('/', "_"));
    let _ = crate::os::fs::write(&path, bytes);
    path
}

#[wasm_bindgen]
pub fn palco_picked(token: f64, paths: &str) {
    file_event(FileEvent::Picked(token as i64, paths.lines().filter(|l| !l.is_empty()).map(PathBuf::from).collect()));
}

#[wasm_bindgen]
pub fn palco_saved(token: f64, ok: bool) {
    file_event(FileEvent::Saved(token as i64, ok));
}

static PASTED: Mutex<Option<String>> = Mutex::new(None);

#[wasm_bindgen]
pub fn palco_pasted(text: String) {
    if let Ok(mut p) = PASTED.lock() {
        *p = Some(text);
    }
    palco_wake();
}

/// The size of the screen or of the keyboard changed.
#[wasm_bindgen]
pub fn palco_wake() {
    if let Some(c) = CTX.get() {
        c.request_repaint();
    }
}

thread_local! {
    static RUNNER: std::cell::RefCell<Option<eframe::WebRunner>> = const { std::cell::RefCell::new(None) };
}

/// What went wrong, when the app stopped for good.
#[wasm_bindgen]
pub fn palco_stopped() -> Option<String> {
    RUNNER.with(|r| r.borrow().as_ref().and_then(|r| r.panic_summary()).map(|p| p.message()))
}

#[wasm_bindgen]
pub async fn palco_start(canvas: web_sys::HtmlCanvasElement, open: Option<String>) -> Result<(), JsValue> {
    let launch = crate::Launch { data_dir: Some("/palco".into()), screenshot: None, open, files: Vec::new() };
    let runner = eframe::WebRunner::new();
    RUNNER.with(|r| *r.borrow_mut() = Some(runner.clone()));
    runner
        .start(canvas, eframe::WebOptions::default(), Box::new(move |cc| Ok(Box::new(crate::app::PalcoApp::new(cc, launch)))))
        .await
}

// ------------------------------------------------------------ the bridge

/// Write what changed to the browser's database. `palco.js` calls it twice a second and
/// when the page goes out of sight.
#[wasm_bindgen]
pub fn palco_flush() {
    let all = crate::os::memory::take_changes();
    if all.is_empty() {
        return;
    }
    for (path, file) in all {
        match file {
            Some((bytes, at)) => keep(&path, &bytes, at.max(1) as f64),
            None => keep(&path, &[], 0.0),
        }
    }
    kept();
}

pub fn random() -> u64 {
    dice().to_bits()
}

/// Ask for what was copied; it comes through `pasted`.
pub fn ask_paste() {
    paste()
}

pub fn pasted() -> Option<String> {
    PASTED.lock().ok()?.take()
}

pub fn on_touch() -> bool {
    touch()
}

pub fn edges() -> [f32; 4] {
    insets().try_into().unwrap_or_default()
}

pub fn init(ctx: &egui::Context) {
    if CTX.set(ctx.clone()).is_ok() {
        ready();
    }
}

/// (egui has its own text box behind the page, with the system's keyboard)
pub fn available() -> bool {
    true
}
pub fn set_typing(_on: bool) {}
pub fn restart() {}
pub fn reopen() {}
pub fn go_home() {}
pub fn take_back() -> bool {
    false
}
pub fn take_events() -> Vec<Event> {
    Vec::new()
}

pub fn take_file_events() -> Vec<FileEvent> {
    FILES.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default()
}

pub fn web_get(_url: &str, _ready: &dyn Fn(&str) -> bool, _timeout: std::time::Duration) -> Result<String, bool> {
    Err(false)
}

mod calls {
    pub fn pick(token: i64, mimes: &str, many: bool) -> bool {
        super::pick(token as f64, mimes, many);
        true
    }
    pub fn save(token: i64, src: &str, name: &str, mime: &str) -> bool {
        let Ok(bytes) = crate::os::fs::read(src) else { return false };
        // our own copy of a big file would fill the browser's storage
        if src.contains("/copias/") || src.contains("/exportar/") {
            let _ = crate::os::fs::remove_file(src);
        }
        super::give(token as f64, &bytes, name, mime);
        true
    }
    /// The system's "share" screen has "Print".
    pub fn print(path: &str, job: &str) -> bool {
        let name = if job.to_lowercase().ends_with(".pdf") { job.to_string() } else { format!("{job}.pdf") };
        save(0, path, &name, "application/pdf")
    }
}

pub use calls::{pick as pick_files, print, save};

pub fn place(_token: i64, _name: &str, _mime: &str) -> bool {
    false
}
pub fn rewrite(_token: i64, _src: &str, _uri: &str) -> bool {
    false
}

pub fn share_text(subject: &str, text: &str) -> bool {
    share(subject, text);
    true
}

pub fn keep_awake(on: bool) {
    awake(on)
}

pub fn battery() -> Option<u8> {
    None
}

/// (the sound library hears no microphone in a browser)
pub fn ask_mic() -> bool {
    true
}

pub fn open_url(_url: &str) -> bool {
    false
}

pub fn usb_settings() -> bool {
    false
}
