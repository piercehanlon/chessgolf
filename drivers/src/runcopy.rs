//! A private copy of the run folder for each start of an engine, so that
//! nothing it writes is left for the next game.
//!
//! Only folders that were made here are ever removed.

use std::fs;
use std::io;
use std::os::unix::fs::{symlink, DirBuilderExt, MetadataExt, PermissionsExt};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

const PREFIX: &str = "chessgolf-run-";

/// A folder that was made here, and what tells it apart from any other.
struct Made {
    path: PathBuf,
    root: PathBuf,
    identity: (u64, u64),
}

static MADE: Mutex<Vec<Made>> = Mutex::new(Vec::new());

/// Removes its folder when it is dropped.
pub struct RunCopy {
    path: PathBuf,
}

impl RunCopy {
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Copies `source`, a canonical path, to a new folder under the temporary
    /// folder (`TMPDIR`, or `/tmp`).
    pub fn of(source: &Path) -> Result<RunCopy, String> {
        let failed = |e: io::Error| format!("could not copy the run folder: {e}");
        let root = fs::canonicalize(std::env::temp_dir()).map_err(failed)?;
        if root.starts_with(source) {
            return Err("the run folder holds the temporary folder".into());
        }
        let copy = make(&root).map_err(failed)?;
        fill(source, source, &copy.path)?;
        Ok(copy)
    }
}

impl Drop for RunCopy {
    fn drop(&mut self) {
        remove(|made| made.path == self.path);
    }
}

fn make(root: &Path) -> io::Result<RunCopy> {
    static NUMBER: AtomicUsize = AtomicUsize::new(0);
    loop {
        let number = NUMBER.fetch_add(1, Ordering::Relaxed);
        let path = root.join(format!("{PREFIX}{}-{number}", std::process::id()));
        match fs::DirBuilder::new().mode(0o700).create(&path) {
            Ok(()) => {
                let meta = fs::symlink_metadata(&path)?;
                if let Ok(mut made) = MADE.lock() {
                    made.push(Made {
                        path: path.clone(),
                        root: root.to_path_buf(),
                        identity: (meta.dev(), meta.ino()),
                    });
                }
                return Ok(RunCopy { path });
            }
            // Left by an earlier process. It is not ours to touch.
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
}

fn fill(source: &Path, from: &Path, to: &Path) -> Result<(), String> {
    let failed = |e: io::Error| format!("could not copy the run folder: {e}");
    for entry in fs::read_dir(from).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let (old, new) = (entry.path(), to.join(entry.file_name()));
        let kind = entry.file_type().map_err(failed)?;
        let name = old.strip_prefix(source).unwrap_or(&old).display();
        if kind.is_dir() {
            fs::create_dir(&new).map_err(failed)?;
            fill(source, &old, &new)?;
        } else if kind.is_file() {
            fs::copy(&old, &new).map_err(failed)?;
        } else if kind.is_symlink() {
            let target = fs::canonicalize(&old)
                .ok()
                .filter(|target| target.starts_with(source))
                .ok_or(format!("the run folder has a link that leaves it: {name}"))?;
            // Relative, so that the copy never points back at the original.
            symlink(relative(from, &target), &new).map_err(failed)?;
        } else {
            return Err(format!("the run folder has a special file: {name}"));
        }
    }
    Ok(())
}

/// The way from the folder `from` to `to`. Both are canonical.
fn relative(from: &Path, to: &Path) -> PathBuf {
    let shared = from
        .components()
        .zip(to.components())
        .take_while(|(a, b)| a == b)
        .count();
    let up = from.components().skip(shared).map(|_| Component::ParentDir);
    let way: PathBuf = up.chain(to.components().skip(shared)).collect();
    if way.as_os_str().is_empty() {
        ".".into()
    } else {
        way
    }
}

/// Removes every copy that is left, before the process ends without unwinding.
pub fn remove_all() {
    remove(|_| true);
}

fn remove(which: impl Fn(&Made) -> bool) {
    let Ok(mut made) = MADE.lock() else { return };
    made.retain(|made| {
        if !which(made) {
            return true;
        }
        // Checked again: it is still the folder that was made here.
        let ours = made.path.parent() == Some(&made.root)
            && fs::symlink_metadata(&made.path)
                .is_ok_and(|m| m.is_dir() && (m.dev(), m.ino()) == made.identity);
        if ours {
            open_up(&made.path);
            // A process that is just dying may still be writing.
            for _ in 0..5 {
                if fs::remove_dir_all(&made.path).is_ok() {
                    break;
                }
                thread::sleep(Duration::from_millis(20));
            }
        }
        false
    });
}

/// Lets folders that an engine closed to itself be removed. Links are not
/// followed.
fn open_up(folder: &Path) {
    let _ = fs::set_permissions(folder, fs::Permissions::from_mode(0o700));
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            open_up(&entry.path());
        }
    }
}
