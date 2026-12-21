use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;

use serde::Serialize;

pub(super) const APP_ID: &str = if cfg!(any(windows, target_os = "macos")) { "Glint" } else { "glint" };

pub(super) fn portable_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    dir.join("glint.portable").is_file().then(|| dir.join("data"))
}

type WriteTask = Box<dyn FnOnce() + Send + 'static>;

fn writer() -> &'static mpsc::Sender<WriteTask> {
    static TX: OnceLock<mpsc::Sender<WriteTask>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<WriteTask>();
        let _ = std::thread::Builder::new().name("glint-store".into()).spawn(move || {
            for task in rx {
                task();
            }
        });
        tx
    })
}

pub(super) fn enqueue_json<T: Serialize + Send + 'static>(path: PathBuf, value: T) {
    let _ = writer().send(Box::new(move || {
        if let Some(dir) = path.parent()
            && !dir.is_dir()
        {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_vec(&value) {
            write_atomic(&path, &json);
        }
    }));
}

pub(super) fn enqueue_json_pretty<T: Serialize + Send + 'static>(path: PathBuf, value: T) {
    let _ = writer().send(Box::new(move || {
        if let Some(dir) = path.parent()
            && !dir.is_dir()
        {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_vec_pretty(&value) {
            write_atomic(&path, &json);
        }
    }));
}

fn unique_tmp(path: &Path) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let stem = path.file_name().and_then(|n| n.to_str()).unwrap_or("glint");
    path.with_file_name(format!(".{stem}.{pid}.{seq}.tmp"))
}

#[cfg(unix)]
pub(super) fn write_private(path: &Path, bytes: &[u8]) {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let tmp = unique_tmp(path);
    let written = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&tmp).and_then(|mut f| f.write_all(bytes));
    if written.is_err() || std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

#[cfg(not(unix))]
pub(super) fn write_private(path: &Path, bytes: &[u8]) {
    write_atomic(path, bytes);
}

pub(super) fn write_atomic(path: &Path, bytes: &[u8]) {
    let _ = write_atomic_result(path, bytes);
}

pub(super) fn write_atomic_result(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = unique_tmp(path);
    if let Err(e) = std::fs::write(&tmp, bytes) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

pub(super) fn protect(plain: &[u8]) -> Option<Vec<u8>> {
    crate::platform::sys::protect(plain)
}

pub(super) fn unprotect(sealed: &[u8]) -> Option<Vec<u8>> {
    crate::platform::sys::unprotect(sealed)
}
