//! xhelp - personal quick cheatsheets in the terminal (Linux, PowerShell, cmd)

mod pager;
mod store;
mod topic;

use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{exit, Command};
use topic::{Line, Paint};

const TEST_STORY: &str = include_str!("../assets/test.xh");
const RESERVED: &[&str] = &[
    "new", "add", "edit", "export", "rm", "sync", "path", "list", "help",
];

const USAGE: &[(&str, &str)] = &[
    ("xhelp <topic>", "show a topic (a unique prefix is enough)"),
    (
        "xhelp new <topic> [file]",
        "write a template to fill in (default ./<topic>.xh)",
    ),
    (
        "xhelp add <file> [topic]",
        "save a filled-in file into your topics (name = file name)",
    ),
    (
        "xhelp export <topic> [file]",
        "copy a stored topic out, edit it, then xhelp add it back",
    ),
    (
        "xhelp edit <topic>",
        "open the stored topic in $EDITOR directly",
    ),
    ("xhelp rm <topic>", "delete a topic"),
    (
        "xhelp sync [git-url]",
        "pull/push topics with git (url only the first time)",
    ),
    ("xhelp path", "show where your topics are stored"),
    ("xhelp -test", "long fake story to try the pager"),
];

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let force = take_flag(&mut args, &["-f", "--force"]);
    let paint = Paint { color: use_color() };
    let a: Vec<&str> = args.iter().map(String::as_str).collect();

    let result = match a.as_slice() {
        [] | ["-h" | "--help" | "help" | "list"] => list(&paint),
        ["-V" | "--version"] => {
            println!("xhelp {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        ["-test"] => {
            show_src(TEST_STORY, &paint);
            Ok(())
        }
        ["path"] => store::ensure()
            .map(|d| println!("{}", d.display()))
            .map_err(err),
        ["new", name, rest @ ..] if rest.len() <= 1 => cmd_new(name, rest.first(), force),
        ["add", file, rest @ ..] if rest.len() <= 1 => cmd_add(file, rest.first()),
        ["export", name, rest @ ..] if rest.len() <= 1 => cmd_export(name, rest.first(), force),
        ["edit", name] => cmd_edit(name),
        ["rm", name] => cmd_rm(name, force),
        ["sync", rest @ ..] if rest.len() <= 1 => cmd_sync(rest.first().copied()),
        [name] if !RESERVED.contains(name) => cmd_show(name, &paint),
        _ => Err("wrong arguments, see: xhelp help".into()),
    };
    if let Err(e) = result {
        eprintln!("xhelp: {e}");
        exit(1);
    }
}

type Res = Result<(), String>;

fn err(e: io::Error) -> String {
    e.to_string()
}

fn take_flag(args: &mut Vec<String>, names: &[&str]) -> bool {
    let before = args.len();
    args.retain(|a| !names.contains(&a.as_str()));
    args.len() != before
}

fn use_color() -> bool {
    if !io::stdout().is_terminal() || std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    // turns on ANSI colors in old Windows consoles; false if not possible
    #[cfg(windows)]
    return crossterm::ansi_support::supports_ansi();
    #[cfg(not(windows))]
    true
}

fn valid_name(name: &str) -> Res {
    let ok = !name.is_empty()
        && !name.starts_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !ok {
        return Err(format!(
            "bad topic name '{name}': use letters, digits, - and _"
        ));
    }
    if RESERVED.contains(&name) {
        return Err(format!("'{name}' is a command, pick another topic name"));
    }
    Ok(())
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

fn write_new(path: &Path, body: &str, force: bool) -> Res {
    if path.exists() && !force {
        return Err(format!(
            "{} already exists (use -f to overwrite)",
            path.display()
        ));
    }
    fs::write(path, body).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn out_file(name: &str, file: Option<&&str>) -> PathBuf {
    match file {
        Some(f) => PathBuf::from(f),
        None => PathBuf::from(format!("{name}.{}", store::EXT)),
    }
}

// ---- show / list ----

fn show_src(src: &str, paint: &Paint) {
    let t = topic::parse(src);
    pager::show(&topic::render(&t, paint), &|s| paint.p(s, "2"));
}

/// Exact name, else the only topic starting with it.
fn resolve(d: &Path, name: &str) -> Result<String, String> {
    let names = store::names(d);
    if names.iter().any(|n| n == name) {
        return Ok(name.to_string());
    }
    let hits: Vec<&String> = names.iter().filter(|n| n.starts_with(name)).collect();
    match hits.as_slice() {
        [one] => Ok(one.to_string()),
        [] => Err(format!("unknown topic '{name}' (xhelp lists them)")),
        many => Err(format!(
            "'{name}' matches several topics: {}",
            many.iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

fn cmd_show(name: &str, paint: &Paint) -> Res {
    let d = store::ensure().map_err(err)?;
    let name = resolve(&d, name)?;
    show_src(&read(&store::path_of(&d, &name))?, paint);
    Ok(())
}

fn list(paint: &Paint) -> Res {
    let d = store::ensure().map_err(err)?;
    let names = store::names(&d);
    let w = names.iter().map(|n| n.len()).max().unwrap_or(0).max(10);
    let mut sec = vec![Line::blank(), paint.title("xhelp topics")];
    for n in &names {
        let desc = fs::read_to_string(store::path_of(&d, n))
            .map(|s| topic::parse(&s).desc)
            .unwrap_or_default();
        sec.push(paint.row(n, &desc, w));
    }
    if names.is_empty() {
        sec.push(paint.note("(none yet: xhelp new <topic>)"));
    }
    let mut usage = vec![Line::blank(), paint.title("usage")];
    let uw = USAGE.iter().map(|u| u.0.len()).max().unwrap_or(0);
    for (c, t) in USAGE {
        usage.push(paint.row(c, t, uw));
    }
    usage.push(paint.note("-f overwrites existing files / skips the rm question"));
    usage.push(paint.note(&format!("topics folder: {}", d.display())));
    usage.push(Line::blank());
    pager::show(&[sec, usage], &|s| paint.p(s, "2"));
    Ok(())
}

// ---- new / add / export / edit / rm ----

fn cmd_new(name: &str, file: Option<&&str>, force: bool) -> Res {
    valid_name(name)?;
    let d = store::ensure().map_err(err)?;
    if store::path_of(&d, name).exists() {
        return Err(format!(
            "topic '{name}' already exists, get it with: xhelp export {name}"
        ));
    }
    let path = out_file(name, file);
    write_new(&path, &topic::TEMPLATE.replace("{name}", name), force)?;
    println!("template written to {}", path.display());
    println!(
        "fill it in, then save it with: xhelp add {}",
        path.display()
    );
    Ok(())
}

fn cmd_export(name: &str, file: Option<&&str>, force: bool) -> Res {
    let d = store::ensure().map_err(err)?;
    let name = resolve(&d, name)?;
    let path = out_file(&name, file);
    write_new(&path, &read(&store::path_of(&d, &name))?, force)?;
    println!("'{name}' copied to {}", path.display());
    println!(
        "after editing save it back with: xhelp add {}",
        path.display()
    );
    Ok(())
}

/// Checks a topic file; returns a warning to print, or an error.
fn check(src: &str) -> Result<Option<String>, String> {
    let t = topic::parse(src);
    if t.items.is_empty() {
        return Err("no sections or rows found, is this an xhelp file?".into());
    }
    if t.desc.is_empty() {
        return Ok(Some(
            "no '@ description' line, the topic list will show it without one".into(),
        ));
    }
    Ok(None)
}

fn cmd_add(file: &str, name: Option<&&str>) -> Res {
    let src_path = Path::new(file);
    let name = match name {
        Some(n) => n.to_string(),
        None => src_path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| {
                format!(
                    "cannot take a topic name from '{file}', give one: xhelp add {file} <topic>"
                )
            })?
            .to_string(),
    };
    valid_name(&name)?;
    let src = read(src_path)?;
    if let Some(w) = check(&src)? {
        eprintln!("xhelp: warning: {w}");
    }
    let d = store::ensure().map_err(err)?;
    let dest = store::path_of(&d, &name);
    let existed = dest.exists();
    fs::write(&dest, &src).map_err(|e| format!("cannot write {}: {e}", dest.display()))?;
    let verb = if existed { "updated" } else { "added" };
    store::autocommit(&d, &format!("{verb} {name}"));
    println!("{verb} topic '{name}' (xhelp {name})");
    Ok(())
}

fn cmd_edit(name: &str) -> Res {
    let d = store::ensure().map_err(err)?;
    let name = match resolve(&d, name) {
        Ok(n) => n,
        Err(_) => {
            valid_name(name)?;
            fs::write(
                store::path_of(&d, name),
                topic::TEMPLATE.replace("{name}", name),
            )
            .map_err(err)?;
            name.to_string()
        }
    };
    let path = store::path_of(&d, &name);
    open_editor(&path)?;
    if let Some(w) = check(&read(&path)?)? {
        eprintln!("xhelp: warning: {w}");
    }
    store::autocommit(&d, &format!("edited {name}"));
    Ok(())
}

fn open_editor(path: &Path) -> Res {
    let configured = std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .ok()
        .filter(|e| !e.trim().is_empty());
    let fallbacks: &[&str] = if cfg!(windows) {
        &["notepad"]
    } else {
        &["nano", "vi"]
    };
    let candidates: Vec<String> = configured
        .into_iter()
        .chain(fallbacks.iter().map(|s| s.to_string()))
        .collect();
    for cmdline in &candidates {
        let mut parts = cmdline.split_whitespace();
        let Some(prog) = parts.next() else { continue };
        let extra: Vec<&str> = parts.collect();
        let mut progs = vec![prog.to_string()];
        if cfg!(windows) {
            progs.push(format!("{prog}.cmd")); // e.g. EDITOR="code -w" -> code.cmd
        }
        for p in progs {
            match Command::new(&p).args(&extra).arg(path).status() {
                Ok(s) if s.success() => return Ok(()),
                Ok(s) => return Err(format!("editor '{p}' exited with {s}")),
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(format!("cannot start editor '{p}': {e}")),
            }
        }
    }
    Err(format!(
        "no editor found, set EDITOR or edit {} yourself",
        path.display()
    ))
}

fn cmd_rm(name: &str, force: bool) -> Res {
    let d = store::ensure().map_err(err)?;
    if !store::path_of(&d, name).exists() {
        return Err(format!(
            "unknown topic '{name}' (give the full name to delete)"
        ));
    }
    if !force {
        print!("delete topic '{name}'? [y/N] ");
        io::stdout().flush().ok();
        let mut ans = String::new();
        io::stdin().read_line(&mut ans).ok();
        if !ans.trim().eq_ignore_ascii_case("y") {
            println!("kept");
            return Ok(());
        }
    }
    fs::remove_file(store::path_of(&d, name)).map_err(err)?;
    store::autocommit(&d, &format!("removed {name}"));
    println!("deleted '{name}'");
    Ok(())
}

// ---- sync ----

fn cmd_sync(url: Option<&str>) -> Res {
    let d = store::ensure().map_err(err)?;
    if !store::is_repo(&d) {
        let Some(url) = url else {
            println!("your topics folder is not a git repo yet: {}", d.display());
            println!("make an empty (private) repo on GitHub etc., then run once:");
            println!("  xhelp sync <git-url>");
            println!(
                "on the first machine this uploads your topics; on the next ones it downloads them"
            );
            return Ok(());
        };
        return sync_setup(&d, url);
    }
    if let Some(url) = url {
        let sub = if store::git(&d, &["remote", "get-url", "origin"]).0 {
            "set-url"
        } else {
            "add"
        };
        let (ok, out) = store::git(&d, &["remote", sub, "origin", url]);
        if !ok {
            return Err(out);
        }
    }
    store::autocommit(&d, "xhelp sync");
    if store::git(&d, &["remote"]).1.is_empty() {
        return Err("no remote set, run: xhelp sync <git-url>".into());
    }
    let has_upstream = store::git(&d, &["rev-parse", "--abbrev-ref", "@{u}"]).0;
    if has_upstream {
        if !store::git_loud(&d, &["pull", "--rebase"]) {
            return Err(format!("pull failed, fix it by hand in {}", d.display()));
        }
        if !store::git_loud(&d, &["push"]) {
            return Err("push failed".into());
        }
    } else if !store::git_loud(&d, &["push", "-u", "origin", "HEAD"]) {
        return Err("push failed".into());
    }
    println!("synced");
    Ok(())
}

fn sync_setup(d: &Path, url: &str) -> Res {
    let (ok, heads) = store::git(d, &["ls-remote", "--heads", url]);
    if !ok {
        return Err(format!("cannot reach {url}:\n{heads}"));
    }
    if heads.is_empty() {
        // empty remote: upload what we have
        for args in [&["init", "-q"][..], &["remote", "add", "origin", url][..]] {
            let (ok, out) = store::git(d, args);
            if !ok {
                return Err(out);
            }
        }
        store::autocommit(d, "xhelp topics");
        if !store::git_loud(d, &["push", "-u", "origin", "HEAD"]) {
            return Err("push failed".into());
        }
        println!("topics uploaded to {url}; later just run: xhelp sync");
        return Ok(());
    }
    // remote has topics: take them, keep the local folder as a backup
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|t| t.as_secs())
        .unwrap_or(0);
    let backup = d.with_file_name(format!("xhelp-backup-{stamp}"));
    fs::rename(d, &backup).map_err(|e| format!("cannot move {} aside: {e}", d.display()))?;
    let cloned = Command::new("git")
        .arg("clone")
        .arg(url)
        .arg(d)
        .status()
        .is_ok_and(|s| s.success());
    if !cloned {
        let _ = fs::remove_dir_all(d);
        fs::rename(&backup, d).map_err(err)?;
        return Err("clone failed, nothing changed".into());
    }
    println!("downloaded topics from {url}");
    println!("your old local topics are in {}", backup.display());
    println!("bring any of them over with: xhelp add <file>");
    Ok(())
}
