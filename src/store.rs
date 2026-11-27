//! Where topics live: one folder of <name>.xh files, optionally a git repo.
//! Linux:   ~/.local/share/xhelp
//! Windows: %APPDATA%\xhelp
//! Override with the XHELP_DIR environment variable.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const EXT: &str = "xh";

/// Starter topic, written on first run.
const SEEDS: &[(&str, &str)] = &[("example", include_str!("../topics/example.xh"))];

pub fn dir() -> PathBuf {
    if let Some(d) = std::env::var_os("XHELP_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(d);
    }
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("xhelp")
}

/// Creates the folder (with starter topics) the first time.
pub fn ensure() -> io::Result<PathBuf> {
    let d = dir();
    if !d.exists() {
        fs::create_dir_all(&d)?;
        for (name, body) in SEEDS {
            fs::write(d.join(format!("{name}.{EXT}")), body)?;
        }
    }
    Ok(d)
}

pub fn path_of(d: &Path, name: &str) -> PathBuf {
    d.join(format!("{name}.{EXT}"))
}

/// Topic names, sorted.
pub fn names(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(d)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == EXT))
        .filter_map(|p| p.file_stem()?.to_str().map(String::from))
        .collect();
    v.sort();
    v
}

// ---- git ----

pub fn is_repo(d: &Path) -> bool {
    d.join(".git").exists()
}

/// Runs git quietly in the folder, returns (success, stdout+stderr).
pub fn git(d: &Path, args: &[&str]) -> (bool, String) {
    match Command::new("git")
        .arg("-C")
        .arg(d)
        .args(args)
        .stdin(Stdio::null())
        .output()
    {
        Ok(o) => {
            let mut s = String::from_utf8_lossy(&o.stdout).into_owned();
            s.push_str(&String::from_utf8_lossy(&o.stderr));
            (o.status.success(), s.trim().to_string())
        }
        Err(e) => (false, format!("cannot run git: {e}")),
    }
}

/// Runs git showing its output (for pull/push/clone).
pub fn git_loud(d: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(d)
        .args(args)
        .status()
        .is_ok_and(|s| s.success())
}

/// If the folder is a git repo, commit all changes locally (no push).
pub fn autocommit(d: &Path, msg: &str) {
    if !is_repo(d) {
        return;
    }
    let (_, status) = git(d, &["status", "--porcelain"]);
    if status.is_empty() {
        return;
    }
    git(d, &["add", "-A"]);
    let (ok, out) = git(d, &["commit", "-q", "-m", msg]);
    if !ok {
        eprintln!("xhelp: git commit failed:\n{out}");
    }
}
