//! A newer Palco installed by Palco itself, when the person asks for it: on Windows (when it
//! was installed by its installer), on Linux as an AppImage, and on Android, where the system
//! still asks. The file comes from the project's releases on GitHub and is only used when its
//! SHA-256 is the one GitHub gives for it. Anywhere else the app opens the page of the release.

use crate::i18n::tr;
use sha2::Digest;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::Duration;

const LIST: &str = "https://api.github.com/repos/cp1975-byte/palco/releases?per_page=15";
const FILES: &str = "https://github.com/cp1975-byte/palco/releases/download/";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// How the file for this kind of device ends.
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

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub version: String,
    url: String,
    /// empty: GitHub does not give one
    sha256: String,
    size: u64,
}

/// Downloaded and checked.
#[derive(Clone, Debug)]
pub struct Ready {
    pub version: String,
    file: PathBuf,
    sha256: String,
}

fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut n = version.trim().trim_start_matches('v').split('.').map(|p| p.parse().ok());
    let all = [n.next()??, n.next()??, n.next()??];
    n.next().is_none().then_some(all)
}

pub fn newer(version: &str, than: &str) -> bool {
    matches!((numbers(version), numbers(than)), (Some(a), Some(b)) if a > b)
}

/// The newest finished release that has a file for this kind of device.
fn newest(list: &str, file: &str) -> Option<Found> {
    let all: serde_json::Value = serde_json::from_str(list).ok()?;
    all.as_array()?
        .iter()
        .filter(|r| r["draft"] != true && r["prerelease"] != true)
        .filter_map(|r| {
            let n = numbers(r["tag_name"].as_str()?)?;
            let f = r["assets"].as_array()?.iter().find(|f| f["name"].as_str().is_some_and(|n| n.ends_with(file)) && f["state"].as_str().is_none_or(|s| s == "uploaded"))?;
            Some((n, f))
        })
        .max_by_key(|(n, _)| *n)
        .map(|(n, f)| Found {
            version: format!("{}.{}.{}", n[0], n[1], n[2]),
            url: f["browser_download_url"].as_str().unwrap_or("").to_string(),
            sha256: f["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).unwrap_or("").to_lowercase(),
            size: f["size"].as_u64().unwrap_or(0),
        })
}

/// Another list, for checks: the variable PALCO_UPDATES, here or when the app was built.
fn other_list() -> Option<String> {
    std::env::var("PALCO_UPDATES").ok().or_else(|| option_env!("PALCO_UPDATES").map(String::from)).filter(|u| !u.is_empty())
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(20)).timeout_read(Duration::from_secs(40)).user_agent(concat!("Palco/", env!("CARGO_PKG_VERSION"))).build()
}

/// What is the newest version? (None: no finished release has a file for this device)
pub fn look() -> Result<Option<Found>, String> {
    let url = other_list().unwrap_or_else(|| LIST.into());
    let answer = agent().get(&url).set("Accept", "application/vnd.github+json").call().map_err(|_| tr("Não foi possível saber: sem ligação à internet?").to_string())?;
    let mut list = String::new();
    answer.into_reader().take(4 << 20).read_to_string(&mut list).map_err(|e| e.to_string())?;
    Ok(newest(&list, FILE))
}

/// The AppImage this Palco runs from.
fn appimage() -> Option<PathBuf> {
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return None;
    }
    std::env::var_os("APPIMAGE").map(PathBuf::from).filter(|p| p.is_file())
}

/// Can this Palco install a newer one by itself?
pub fn possible() -> bool {
    if cfg!(target_os = "android") {
        return true;
    }
    if cfg!(windows) {
        return std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("unins000.exe").is_file())).unwrap_or(false);
    }
    appimage().is_some()
}

/// Where the newer one waits: beside the AppImage (to take its place in one move), or in a
/// folder of our own.
fn place() -> Result<PathBuf, String> {
    if let Some(a) = appimage() {
        let name = a.file_name().unwrap_or_default().to_string_lossy().into_owned();
        return Ok(a.with_file_name(format!(".{name}.novo")));
    }
    let dir = own_folder().ok_or("?")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(format!("palco{FILE}")))
}

fn own_folder() -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    return crate::android_app()?.internal_data_path().map(|d| d.join("atualizacao"));
    #[cfg(not(target_os = "android"))]
    dirs::cache_dir().map(|d| d.join("Palco").join("atualizacao"))
}

/// At start: what an earlier update left behind.
pub fn tidy() {
    if appimage().is_some() {
        if let Ok(p) = place() {
            let _ = std::fs::remove_file(p);
        }
    } else if let Some(d) = own_folder() {
        let _ = std::fs::remove_dir_all(d);
    }
}

fn sum_of(file: &Path) -> Result<String, String> {
    let mut f = std::fs::File::open(file).map_err(|e| e.to_string())?;
    let mut h = sha2::Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        match f.read(&mut buf).map_err(|e| e.to_string())? {
            0 => break,
            n => h.update(&buf[..n]),
        }
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Bring the newest version, check it and keep it ready. `done`: thousandths.
pub fn fetch(done: &AtomicU32, cancel: &AtomicBool) -> Result<Ready, String> {
    let found = look()?.filter(|f| newer(&f.version, VERSION)).ok_or_else(|| tr("Tem a versão mais recente.").to_string())?;
    if other_list().is_none() && !found.url.starts_with(FILES) {
        return Err(tr("o ficheiro descarregado não é o que foi publicado").into());
    }
    let to = place()?;
    let r = download(&found, &to, done, cancel);
    if r.is_err() {
        let _ = std::fs::remove_file(&to);
    }
    r.map(|_| Ready { version: found.version, file: to, sha256: found.sha256 })
}

fn download(found: &Found, to: &Path, done: &AtomicU32, cancel: &AtomicBool) -> Result<(), String> {
    let wrong = || tr("o ficheiro descarregado não é o que foi publicado").to_string();
    if found.sha256.len() != 64 || found.size == 0 {
        return Err(wrong());
    }
    let mut from = agent().get(&found.url).call().map_err(|e| e.to_string())?.into_reader().take(found.size + 1);
    let mut f = std::fs::File::create(to).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 1 << 16];
    let mut got = 0u64;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(String::new());
        }
        match from.read(&mut buf).map_err(|e| e.to_string())? {
            0 => break,
            n => {
                f.write_all(&buf[..n]).map_err(|e| e.to_string())?;
                got += n as u64;
                done.store((got * 1000 / found.size).min(1000) as u32, Ordering::Relaxed);
            }
        }
    }
    f.sync_all().map_err(|e| e.to_string())?;
    drop(f);
    if got != found.size || sum_of(to)? != found.sha256 {
        return Err(wrong());
    }
    Ok(())
}

static WAITING: Mutex<Option<Ready>> = Mutex::new(None);

/// Use it. Android: the system asks now. Computer: `finish` does it when the window has closed
/// (true: close the window).
pub fn install(r: Ready) -> bool {
    #[cfg(target_os = "android")]
    {
        crate::ime::install(&r.file.to_string_lossy());
        false
    }
    #[cfg(not(target_os = "android"))]
    {
        *WAITING.lock().unwrap_or_else(|e| e.into_inner()) = Some(r);
        true
    }
}

/// Called last, with the library saved and the window closed.
pub fn finish() {
    let Some(r) = WAITING.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    if let Err(e) = put_in_place(&r) {
        eprintln!("update: {e}");
    }
}

fn put_in_place(r: &Ready) -> Result<(), String> {
    // (it may have waited for hours)
    if sum_of(&r.file)? != r.sha256 {
        return Err(tr("o ficheiro descarregado não é o que foi publicado").into());
    }
    #[cfg(windows)]
    {
        // the installer shows its progress, and opens Palco again (see palco.iss)
        std::process::Command::new(&r.file).args(["/SP-", "/SILENT", "/NORESTART", "/CLOSEAPPLICATIONS", "/REOPEN=1"]).arg(format!("/LOG={}", r.file.with_extension("log").display())).spawn().map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    if let Some(a) = appimage() {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&a).map(|m| m.permissions().mode()).unwrap_or(0) | 0o755;
        std::fs::set_permissions(&r.file, std::fs::Permissions::from_mode(mode)).map_err(|e| e.to_string())?;
        std::fs::rename(&r.file, &a).map_err(|e| e.to_string())?;
        let mut new = std::process::Command::new(&a);
        for k in ["APPIMAGE", "APPDIR", "ARGV0", "OWD"] {
            new.env_remove(k);
        }
        new.spawn().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// `palco --update`: the same without the window.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn from_terminal() -> Result<(), String> {
    if !possible() {
        return Err("this Palco cannot install a newer one by itself: https://github.com/cp1975-byte/palco/releases/latest".into());
    }
    let r = fetch(&AtomicU32::new(0), &AtomicBool::new(false))?;
    eprintln!("{} -> {}", VERSION, r.version);
    put_in_place(&r)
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
            {"tag_name":"v0.13.1","draft":false,"prerelease":false,"assets":[{"name":"Palco-0.13.1-mac.dmg","state":"starter"}]},
            {"tag_name":"v0.13.0","draft":false,"prerelease":false,"assets":[{"name":"Palco-0.13.0-mac.dmg","state":"uploaded","size":7,"digest":"sha256:AB","browser_download_url":"https://x/y"}]},
            {"tag_name":"models-1","draft":false,"prerelease":false,"assets":[{"name":"x.apk"}]},
            {"tag_name":"v0.9.0","draft":false,"prerelease":false,"assets":[{"name":"palco-0.9.0.apk"}]},
            {"tag_name":"v0.12.1","draft":false,"prerelease":false,"assets":[{"name":"palco-0.12.1.apk"},{"name":"Palco-0.12.1-mac.dmg"}]}]"#;
        let version = |f| newest(list, f).map(|f| f.version);
        assert_eq!(version(".apk").as_deref(), Some("0.12.1"));
        assert_eq!(newest(list, ".dmg"), Some(Found { version: "0.13.0".into(), url: "https://x/y".into(), sha256: "ab".into(), size: 7 }));
        assert_eq!(version(".ipa"), None);
        assert_eq!(newest("<html>", ".apk"), None);
    }

    /// Only the very file that was published is kept.
    #[test]
    fn a_wrong_file_is_refused() {
        let body = b"a newer Palco".to_vec();
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/f", server.local_addr().unwrap());
        let send = body.clone();
        std::thread::spawn(move || {
            for c in server.incoming().flatten() {
                let mut c = c;
                let _ = c.read(&mut [0u8; 2048]);
                let _ = c.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", send.len()).as_bytes());
                let _ = c.write_all(&send);
            }
        });
        let to = std::env::temp_dir().join(format!("palco-renew-{}", std::process::id()));
        let sum: String = sha2::Sha256::digest(&body).iter().map(|b| format!("{b:02x}")).collect();
        let try_it = |sha256: &str, size: usize| {
            let f = Found { version: "9.0.0".into(), url: url.clone(), sha256: sha256.into(), size: size as u64 };
            download(&f, &to, &AtomicU32::new(0), &AtomicBool::new(false))
        };
        assert_eq!(try_it(&sum, body.len()), Ok(()));
        assert!(try_it(&"0".repeat(64), body.len()).is_err() && try_it("", body.len()).is_err());
        assert!(try_it(&sum, body.len() - 1).is_err() && try_it(&sum, body.len() + 1).is_err());
        let _ = std::fs::remove_file(&to);
    }
}
