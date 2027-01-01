//! What the system gives on a Mac, an iPhone or an iPad (`apple/PalcoApple.m`), behind the
//! same functions as the Android bridge (see `ime.rs`, which uses this as its `imp`).

use super::FileEvent;
use eframe::egui::{self, Event, Key, Modifiers};
use std::collections::HashMap;
use std::ffi::{c_char, CStr, CString};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};

/// The same as `PalcoCallbacks` in `PalcoApple.m`.
#[repr(C)]
struct Callbacks {
    picked: extern "C" fn(i64, *const c_char),
    saved: extern "C" fn(i64, bool),
    page: extern "C" fn(i64, *const c_char),
    opened: extern "C" fn(*const c_char),
    typed: extern "C" fn(*const c_char),
    key: extern "C" fn(i32, bool),
    wake: extern "C" fn(),
}

extern "C" {
    fn palco_start(c: *const Callbacks);
    fn palco_web_load(token: i64, url: *const c_char);
    fn palco_web_finish(token: i64);
    fn palco_keep_awake(on: bool);
    fn palco_battery() -> i32;
    fn palco_ask_mic() -> bool;
}

#[cfg(target_os = "ios")]
extern "C" {
    fn palco_pick(token: i64, mimes: *const c_char, many: bool) -> bool;
    fn palco_save(token: i64, src: *const c_char, name: *const c_char) -> bool;
    fn palco_place(token: i64, name: *const c_char) -> bool;
    fn palco_rewrite(token: i64, src: *const c_char, mark: *const c_char) -> bool;
    fn palco_share_text(text: *const c_char) -> bool;
    fn palco_print(path: *const c_char, job: *const c_char) -> bool;
    fn palco_midi_bluetooth() -> bool;
    fn palco_copy(text: *const c_char);
    fn palco_has_text() -> bool;
    fn palco_paste() -> *mut c_char;
    fn palco_free(s: *mut c_char);
    fn palco_insets(out: *mut f32);
    fn palco_hook_view();
}

static CTX: OnceLock<egui::Context> = OnceLock::new();
static FILES: Mutex<Vec<FileEvent>> = Mutex::new(Vec::new());
static PENDING: Mutex<Vec<Event>> = Mutex::new(Vec::new());
/// Pages being loaded in the hidden browser, by request number.
static PAGES: Mutex<Option<HashMap<i64, Sender<String>>>> = Mutex::new(None);
static NEXT_PAGE: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1);

extern "C" fn wake() {
    if let Some(c) = CTX.get() {
        c.request_repaint();
    }
}

fn text(s: *const c_char) -> String {
    if s.is_null() {
        return String::new();
    }
    // SAFETY: the bridge passes a text that ends in zero and lives for the whole call
    unsafe { CStr::from_ptr(s) }.to_string_lossy().into_owned()
}

fn c(s: &str) -> CString {
    CString::new(s.replace('\0', " ")).unwrap_or_default()
}

fn file_event(e: FileEvent) {
    if let Ok(mut q) = FILES.lock() {
        q.push(e);
    }
    wake();
}

fn lines(s: *const c_char) -> Vec<PathBuf> {
    text(s).lines().filter(|l| !l.is_empty()).map(PathBuf::from).collect()
}

extern "C" fn on_picked(token: i64, paths: *const c_char) {
    file_event(FileEvent::Picked(token, lines(paths)));
}

extern "C" fn on_saved(token: i64, ok: bool) {
    file_event(FileEvent::Saved(token, ok));
}

extern "C" fn on_opened(paths: *const c_char) {
    file_event(FileEvent::Opened(lines(paths)));
}

extern "C" fn on_page(token: i64, html: *const c_char) {
    if let Ok(p) = PAGES.lock() {
        if let Some(tx) = p.as_ref().and_then(|m| m.get(&token)) {
            let _ = tx.send(text(html));
        }
    }
}

fn push(events: impl IntoIterator<Item = Event>) {
    if let Ok(mut q) = PENDING.lock() {
        q.extend(events);
    }
    wake();
}

fn key_event(key: Key, pressed: bool, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: None, pressed, repeat: false, modifiers }
}

/// Typed on the on-screen keyboard (or on a real one, while a text field has the cursor).
fn typed_events(s: &str) -> Vec<Event> {
    let mut out = Vec::new();
    for (i, part) in s.replace("\r\n", "\n").replace('\r', "\n").split('\n').enumerate() {
        if i > 0 {
            out.push(key_event(Key::Enter, true, Modifiers::NONE));
            out.push(key_event(Key::Enter, false, Modifiers::NONE));
        }
        if !part.is_empty() {
            out.push(Event::Text(part.to_string()));
        }
    }
    out
}

extern "C" fn on_typed(s: *const c_char) {
    push(typed_events(&text(s)));
}

/// A key of a real keyboard, or of a pedal, by its USB number.
fn hid_key(code: i32) -> Option<Key> {
    const LETTERS: [Key; 26] = [
        Key::A, Key::B, Key::C, Key::D, Key::E, Key::F, Key::G, Key::H, Key::I, Key::J, Key::K, Key::L, Key::M, Key::N, Key::O, Key::P, Key::Q, Key::R, Key::S, Key::T, Key::U, Key::V, Key::W, Key::X,
        Key::Y, Key::Z,
    ];
    const DIGITS: [Key; 10] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9, Key::Num0];
    const F: [Key; 12] = [Key::F1, Key::F2, Key::F3, Key::F4, Key::F5, Key::F6, Key::F7, Key::F8, Key::F9, Key::F10, Key::F11, Key::F12];
    Some(match code {
        0x04..=0x1D => LETTERS[code as usize - 0x04],
        0x1E..=0x27 => DIGITS[code as usize - 0x1E],
        0x28 | 0x58 => Key::Enter,
        0x29 => Key::Escape,
        0x2A => Key::Backspace,
        0x2B => Key::Tab,
        0x2C => Key::Space,
        0x3A..=0x45 => F[code as usize - 0x3A],
        0x4A => Key::Home,
        0x4B => Key::PageUp,
        0x4C => Key::Delete,
        0x4D => Key::End,
        0x4E => Key::PageDown,
        0x4F => Key::ArrowRight,
        0x50 => Key::ArrowLeft,
        0x51 => Key::ArrowDown,
        0x52 => Key::ArrowUp,
        _ => return None,
    })
}

/// The Shift, Ctrl, Alt and Cmd keys held down.
static HELD: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
static TYPING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn modifiers(held: u8) -> Modifiers {
    // bits: Ctrl, Shift, Alt, Cmd on the left, and the same on the right
    let on = |i: u8| held & (0x11 << i) != 0;
    Modifiers { alt: on(2), ctrl: on(0), shift: on(1), mac_cmd: on(3), command: on(3) }
}

/// What a real key does. While typing, letters, Return, Tab and Backspace already come
/// through the text field: only the others are passed, and the Cmd shortcuts.
fn hid_event(code: i32, down: bool, typing: bool, m: Modifiers, paste: impl Fn() -> Option<String>) -> Option<Event> {
    let key = hid_key(code)?;
    if m.command && down {
        match key {
            Key::C => return Some(Event::Copy),
            Key::X => return Some(Event::Cut),
            Key::V => return paste().map(Event::Paste),
            _ => {}
        }
    }
    let through_text = (0x04..=0x2C).contains(&code) && key != Key::Escape || code == 0x58;
    (!typing || m.command || !through_text).then(|| key_event(key, down, m))
}

extern "C" fn on_key(code: i32, down: bool) {
    use std::sync::atomic::Ordering::Relaxed;
    if (0xE0..=0xE7).contains(&code) {
        let bit = 1u8 << (code - 0xE0);
        if down {
            HELD.fetch_or(bit, Relaxed);
        } else {
            HELD.fetch_and(!bit, Relaxed);
        }
        return;
    }
    push(hid_event(code, down, TYPING.load(Relaxed), modifiers(HELD.load(Relaxed)), paste));
}

/// Before the window exists: files the app is opened with arrive very early.
pub fn before_start() {
    static CB: Callbacks = Callbacks { picked: on_picked, saved: on_saved, page: on_page, opened: on_opened, typed: on_typed, key: on_key, wake };
    unsafe { palco_start(&CB) }
}

pub fn init(ctx: &egui::Context) {
    let _ = CTX.set(ctx.clone());
    #[cfg(target_os = "ios")]
    unsafe {
        palco_hook_view()
    }
}

pub fn available() -> bool {
    cfg!(target_os = "ios")
}

/// (winit itself shows and hides the keyboard)
pub fn set_typing(on: bool) {
    TYPING.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn restart() {}
pub fn reopen() {}
pub fn go_home() {}

pub fn take_back() -> bool {
    false
}

pub fn take_events() -> Vec<Event> {
    PENDING.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default()
}

pub fn take_file_events() -> Vec<FileEvent> {
    FILES.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default()
}

/// Load `url` in the hidden browser: the first page that `ready` accepts, else the last seen.
pub fn web_get(url: &str, ready: &dyn Fn(&str) -> bool, timeout: std::time::Duration) -> Result<String, bool> {
    // no window (the tests, `--analyse`): nobody would answer
    if CTX.get().is_none() {
        return Err(false);
    }
    let token = NEXT_PAGE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (tx, rx) = channel();
    PAGES.lock().map_err(|_| false)?.get_or_insert_with(HashMap::new).insert(token, tx);
    unsafe { palco_web_load(token, c(url).as_ptr()) };
    let mut last = Err(false);
    let end = std::time::Instant::now() + timeout;
    while let Some(left) = end.checked_duration_since(std::time::Instant::now()) {
        match rx.recv_timeout(left) {
            Ok(html) if html.is_empty() => {}
            Ok(html) => {
                let done = ready(&html);
                last = Ok(html);
                if done {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    if let Ok(mut p) = PAGES.lock() {
        if let Some(m) = p.as_mut() {
            m.remove(&token);
        }
    }
    unsafe { palco_web_finish(token) };
    last
}

pub fn keep_awake(on: bool) {
    unsafe { palco_keep_awake(on) }
}

pub fn battery() -> Option<u8> {
    u8::try_from(unsafe { palco_battery() }).ok().filter(|v| *v <= 100)
}

pub fn ask_mic() -> bool {
    unsafe { palco_ask_mic() }
}

/// (egui's own `open_url` does it)
pub fn open_url(_url: &str) -> bool {
    false
}

pub fn usb_settings() -> bool {
    false
}

#[cfg(target_os = "ios")]
mod phone {
    use super::*;

    pub fn pick(token: i64, mimes: &str, many: bool) -> bool {
        unsafe { palco_pick(token, c(mimes).as_ptr(), many) }
    }
    pub fn save(token: i64, src: &str, name: &str, _mime: &str) -> bool {
        unsafe { palco_save(token, c(src).as_ptr(), c(name).as_ptr()) }
    }
    pub fn place(token: i64, name: &str, _mime: &str) -> bool {
        unsafe { palco_place(token, c(name).as_ptr()) }
    }
    pub fn rewrite(token: i64, src: &str, mark: &str) -> bool {
        unsafe { palco_rewrite(token, c(src).as_ptr(), c(mark).as_ptr()) }
    }
    pub fn share_text(_subject: &str, text: &str) -> bool {
        unsafe { palco_share_text(c(text).as_ptr()) }
    }
    pub fn print(path: &str, job: &str) -> bool {
        unsafe { palco_print(c(path).as_ptr(), c(job).as_ptr()) }
    }
    pub fn midi_bluetooth() -> bool {
        unsafe { palco_midi_bluetooth() }
    }
    pub fn copy(text: &str) {
        unsafe { palco_copy(c(text).as_ptr()) }
    }
    pub fn has_text() -> bool {
        unsafe { palco_has_text() }
    }
    pub fn paste() -> Option<String> {
        let p = unsafe { palco_paste() };
        (!p.is_null()).then(|| {
            let s = text(p);
            unsafe { palco_free(p) };
            s
        })
    }
    pub fn insets() -> [f32; 4] {
        let mut v = [0.0; 4];
        unsafe { palco_insets(v.as_mut_ptr()) };
        v
    }
}

#[cfg(target_os = "ios")]
pub use phone::*;

#[cfg(target_os = "macos")]
mod mac {
    pub fn pick(_token: i64, _mimes: &str, _many: bool) -> bool {
        false
    }
    pub fn save(_token: i64, _src: &str, _name: &str, _mime: &str) -> bool {
        false
    }
    pub fn place(_token: i64, _name: &str, _mime: &str) -> bool {
        false
    }
    pub fn rewrite(_token: i64, _src: &str, _uri: &str) -> bool {
        false
    }
    pub fn share_text(_subject: &str, _text: &str) -> bool {
        false
    }
    /// The PDF opens in Preview, which prints it.
    pub fn print(path: &str, _job: &str) -> bool {
        std::process::Command::new("open").arg(path).spawn().is_ok()
    }
    pub fn paste() -> Option<String> {
        None
    }
}

#[cfg(target_os = "macos")]
pub use mac::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pedal_turns_pages_and_typing_is_not_doubled() {
        let none = || None;
        let ev = |code, typing| hid_event(code, true, typing, Modifiers::NONE, none);
        // the M-VAVE and the AirTurn: arrows or Page Down
        assert_eq!(ev(0x51, false), Some(key_event(Key::ArrowDown, true, Modifiers::NONE)));
        assert_eq!(ev(0x4E, false), Some(key_event(Key::PageDown, true, Modifiers::NONE)));
        assert_eq!(ev(0x2C, false), Some(key_event(Key::Space, true, Modifiers::NONE)));
        // in a text field the letters, the space and Return already came as text
        for code in [0x04, 0x28, 0x2A, 0x2B, 0x2C, 0x58] {
            assert_eq!(ev(code, true), None, "{code:#x}");
        }
        assert!(ev(0x50, true).is_some() && ev(0x29, true).is_some());
        let cmd = modifiers(1 << 3);
        assert_eq!(hid_event(0x19, true, true, cmd, || Some("la".into())), Some(Event::Paste("la".into())));
        assert_eq!(hid_event(0x1D, true, true, cmd, none), Some(key_event(Key::Z, true, cmd)));
    }

    #[test]
    fn return_on_the_screen_keyboard_is_a_key() {
        let e = typed_events("ção\n");
        assert_eq!(e[0], Event::Text("ção".into()));
        assert_eq!(e[1], key_event(Key::Enter, true, Modifiers::NONE));
        assert_eq!(e.len(), 3);
    }
}
