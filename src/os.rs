//! Files, clock and background work, the same everywhere: the standard library on phones
//! and computers, and in the web version (a browser has none of the three) a small
//! replacement. There the files live in memory and are written to the browser's own
//! database (`web/palco.js`); background work is done at once.

#[cfg(not(target_arch = "wasm32"))]
pub use std::{fs, thread, time};

#[cfg(target_arch = "wasm32")]
pub use web_time as time;

/// Folder for files that need not last.
pub fn temp_dir() -> std::path::PathBuf {
    #[cfg(target_arch = "wasm32")]
    return "/tmp".into();
    #[cfg(not(target_arch = "wasm32"))]
    std::env::temp_dir()
}

/// (`Path::exists` and the like ask the real disk, which a browser lacks)
pub fn is_file(p: impl AsRef<std::path::Path>) -> bool {
    fs::metadata(p).is_ok_and(|m| m.is_file())
}

#[cfg(target_arch = "wasm32")]
pub mod thread {
    /// Done on the spot. Work that never ends must not come here.
    pub struct JoinHandle<T>(T);

    impl<T> JoinHandle<T> {
        pub fn join(self) -> Result<T, Box<dyn std::any::Any + Send>> {
            Ok(self.0)
        }
    }

    pub fn spawn<T>(f: impl FnOnce() -> T) -> JoinHandle<T> {
        JoinHandle(f())
    }

    pub fn sleep(_: std::time::Duration) {}
}

// (compiled for the tests too: the rules of a file system are easy to get wrong)
#[cfg(any(target_arch = "wasm32", test))]
pub mod memory {
    use std::collections::{BTreeMap, BTreeSet};
    use std::io::{Cursor, Error, ErrorKind, Result};
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    #[cfg(not(target_arch = "wasm32"))]
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    #[cfg(target_arch = "wasm32")]
    use web_time::{Duration, SystemTime, UNIX_EPOCH};

    #[derive(Clone)]
    struct Entry {
        bytes: Arc<[u8]>,
        /// milliseconds since 1970
        at: u64,
    }

    #[derive(Default)]
    struct Disk {
        files: BTreeMap<PathBuf, Entry>,
        dirs: BTreeSet<PathBuf>,
        /// changed since the last `take_changes`
        changed: BTreeSet<PathBuf>,
    }

    static DISK: Mutex<Disk> = Mutex::new(Disk { files: BTreeMap::new(), dirs: BTreeSet::new(), changed: BTreeSet::new() });

    fn disk() -> std::sync::MutexGuard<'static, Disk> {
        DISK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn missing() -> Error {
        Error::new(ErrorKind::NotFound, "not found")
    }

    fn now() -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
    }

    impl Disk {
        fn put(&mut self, p: &Path, e: Entry) {
            self.files.insert(p.to_path_buf(), e);
            self.changed.insert(p.to_path_buf());
        }

        fn take(&mut self, p: &Path) -> Result<Entry> {
            let e = self.files.remove(p).ok_or_else(missing)?;
            self.changed.insert(p.to_path_buf());
            Ok(e)
        }
    }

    /// A file that was in the browser's database when the app started.
    pub fn restore(path: &str, bytes: Vec<u8>, at: u64) {
        disk().files.insert(path.into(), Entry { bytes: bytes.into(), at });
    }

    /// What to write to the database: each path with its bytes, or None when it is gone.
    #[allow(clippy::type_complexity)]
    pub fn take_changes() -> Vec<(String, Option<(Arc<[u8]>, u64)>)> {
        let mut d = disk();
        let changed = std::mem::take(&mut d.changed);
        changed.into_iter().filter(|p| !p.starts_with("/tmp")).map(|p| (p.to_string_lossy().into_owned(), d.files.get(&p).map(|e| (e.bytes.clone(), e.at)))).collect()
    }

    pub fn read(p: impl AsRef<Path>) -> Result<Vec<u8>> {
        disk().files.get(p.as_ref()).map(|e| e.bytes.to_vec()).ok_or_else(missing)
    }

    pub fn read_to_string(p: impl AsRef<Path>) -> Result<String> {
        String::from_utf8(read(p)?).map_err(|e| Error::new(ErrorKind::InvalidData, e))
    }

    pub fn write(p: impl AsRef<Path>, b: impl AsRef<[u8]>) -> Result<()> {
        disk().put(p.as_ref(), Entry { bytes: b.as_ref().into(), at: now() });
        Ok(())
    }

    pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> Result<()> {
        let mut d = disk();
        let e = d.take(from.as_ref())?;
        d.put(to.as_ref(), e);
        Ok(())
    }

    pub fn copy(from: impl AsRef<Path>, to: impl AsRef<Path>) -> Result<u64> {
        let mut d = disk();
        let bytes = d.files.get(from.as_ref()).ok_or_else(missing)?.bytes.clone();
        let n = bytes.len() as u64;
        d.put(to.as_ref(), Entry { bytes, at: now() });
        Ok(n)
    }

    pub fn remove_file(p: impl AsRef<Path>) -> Result<()> {
        disk().take(p.as_ref()).map(|_| ())
    }

    pub fn create_dir_all(p: impl AsRef<Path>) -> Result<()> {
        disk().dirs.extend(p.as_ref().ancestors().map(Path::to_path_buf));
        Ok(())
    }

    pub fn remove_dir_all(p: impl AsRef<Path>) -> Result<()> {
        let mut d = disk();
        let gone: Vec<PathBuf> = d.files.keys().filter(|f| f.starts_with(p.as_ref())).cloned().collect();
        for f in gone {
            d.take(&f)?;
        }
        d.dirs.retain(|x| !x.starts_with(p.as_ref()));
        Ok(())
    }

    pub struct DirEntry(PathBuf);

    impl DirEntry {
        pub fn path(&self) -> PathBuf {
            self.0.clone()
        }
        pub fn file_name(&self) -> std::ffi::OsString {
            self.0.file_name().unwrap_or_default().to_os_string()
        }
    }

    pub fn read_dir(p: impl AsRef<Path>) -> Result<std::vec::IntoIter<Result<DirEntry>>> {
        let (p, d) = (p.as_ref(), disk());
        let mut found: BTreeSet<PathBuf> = d.dirs.iter().filter(|x| x.parent() == Some(p)).cloned().collect();
        for f in d.files.keys() {
            // the file itself, or the folder inside `p` it is in
            found.extend(f.ancestors().find(|a| a.parent() == Some(p)).map(Path::to_path_buf));
        }
        if found.is_empty() && !d.dirs.contains(p) {
            return Err(missing());
        }
        Ok(found.into_iter().map(|x| Ok(DirEntry(x))).collect::<Vec<_>>().into_iter())
    }

    pub struct Metadata {
        len: Option<u64>,
        at: u64,
    }

    #[allow(clippy::len_without_is_empty)]
    impl Metadata {
        pub fn is_file(&self) -> bool {
            self.len.is_some()
        }
        pub fn is_dir(&self) -> bool {
            self.len.is_none()
        }
        pub fn len(&self) -> u64 {
            self.len.unwrap_or(0)
        }
        pub fn modified(&self) -> Result<SystemTime> {
            Ok(UNIX_EPOCH + Duration::from_millis(self.at))
        }
    }

    pub fn metadata(p: impl AsRef<Path>) -> Result<Metadata> {
        let (p, d) = (p.as_ref(), disk());
        if let Some(e) = d.files.get(p) {
            return Ok(Metadata { len: Some(e.bytes.len() as u64), at: e.at });
        }
        if d.dirs.contains(p) || d.files.keys().any(|f| f.starts_with(p)) {
            return Ok(Metadata { len: None, at: 0 });
        }
        Err(missing())
    }

    pub struct File;

    impl File {
        pub fn open(p: impl AsRef<Path>) -> Result<Cursor<Arc<[u8]>>> {
            disk().files.get(p.as_ref()).map(|e| Cursor::new(e.bytes.clone())).ok_or_else(missing)
        }
        /// (only the recorder writes piece by piece, and a browser gives it no microphone)
        pub fn create(_: impl AsRef<Path>) -> Result<Cursor<Vec<u8>>> {
            Err(Error::new(ErrorKind::Unsupported, "not in a browser"))
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use memory as fs;

#[cfg(test)]
mod tests {
    use super::memory as fs;

    #[test]
    fn files_in_memory_behave_like_files() {
        fs::create_dir_all("/palco/anexos").unwrap();
        assert!(fs::read("/palco/library.json").is_err());
        fs::write("/palco/library.tmp", "{}").unwrap();
        fs::rename("/palco/library.tmp", "/palco/library.json").unwrap();
        fs::write("/palco/anexos/a.pdf", b"pdf").unwrap();
        fs::write("/tmp/x", b"not kept").unwrap();
        assert_eq!(fs::read_to_string("/palco/library.json").unwrap(), "{}");
        let names = |d: &str| fs::read_dir(d).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect::<Vec<_>>();
        assert_eq!(names("/palco"), ["anexos", "library.json"]);
        assert!(fs::metadata("/palco/anexos").unwrap().is_dir());
        assert_eq!(fs::metadata("/palco/anexos/a.pdf").unwrap().len(), 3);
        // the database gets the last state of each, and nothing from the temporary folder
        let got = fs::take_changes();
        assert_eq!(got.iter().map(|(p, b)| (p.as_str(), b.is_some())).collect::<Vec<_>>(), [("/palco/anexos/a.pdf", true), ("/palco/library.json", true), ("/palco/library.tmp", false)]);
        fs::remove_dir_all("/palco/anexos").unwrap();
        assert!(fs::metadata("/palco/anexos").is_err());
        assert_eq!(fs::take_changes().len(), 1);
        assert!(fs::take_changes().is_empty());
    }
}
