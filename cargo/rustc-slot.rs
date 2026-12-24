//! Every compile on this Mac goes through here (rustc-wrapper in config.toml), whichever session or worktree starts it:
//! at most 6 compilers at once, at low priority, the others wait; and a library compiled in one worktree is taken from sccache in the next.
//!   rustc -O --edition 2024 ~/dotfiles/cargo/rustc-slot.rs -o ~/.cargo/bin/rustc-slot     after a change here, or on a new Mac
//!   RUSTC_SLOTS=10 cargo build     another limit for one build
//!   sccache --show-stats           how much came from the cache
//! Not a script: macOS takes cargo's DYLD_ variables from whatever /usr/bin/perl or /bin/bash starts, and rustc's own tools
//! then don't find their libraries (2026-12-24).

use std::{env, ffi::OsString, fs, hash::{DefaultHasher, Hash, Hasher}, os::unix::process::{CommandExt, ExitStatusExt}, path::{Path, PathBuf}, process::{Command, exit}, thread, time::Duration};

const SCCACHE: &str = "/opt/homebrew/bin/sccache";

unsafe extern "C" {
    fn getpriority(which: i32, who: u32) -> i32;
    fn setpriority(which: i32, who: u32, nice: i32) -> i32;
}

fn main() {
    let cmd: Vec<_> = env::args_os().skip(1).collect();
    let arg = |f: &dyn Fn(&str) -> bool| cmd.iter().any(|a| a.to_str().is_some_and(f));
    // Cargo asking rustc for its version and targets, not a compile.
    if !arg(&|a| a == "--crate-name") || arg(&|a| a.starts_with("--print")) {
        fail(&cmd[0], Command::new(&cmd[0]).args(&cmd[1..]).exec());
    }

    // Behind the apps in front. sccache's server compiles too, and has the priority of whoever started it.
    unsafe { if getpriority(0, 0) < 10 { setpriority(0, 0, 10); } }

    // Code compiled incrementally (a project's own) can't come from the cache.
    let mut run = if Path::new(SCCACHE).exists() && !arg(&|a| a.trim_start_matches("-C").starts_with("incremental=")) {
        let mut c = Command::new(SCCACHE);
        c.args(&cmd).env_remove("CARGO_INCREMENTAL"); // sccache refuses to run with it
        if let Some(out) = shared_out() { c.env("OUT_DIR", out); }
        c.env("SCCACHE_CACHE_SIZE", "5G").env("SCCACHE_IGNORE_SERVER_IO_ERROR", "1"); // a broken cache compiles as usual
        c
    } else {
        let mut c = Command::new(&cmd[0]);
        c.args(&cmd[1..]);
        c
    };

    let slots = env::var("RUSTC_SLOTS").ok().and_then(|n| n.parse().ok()).filter(|n| *n > 0).unwrap_or(6);
    let dir = env::var_os("RUSTC_SLOTS_DIR").map_or_else(|| PathBuf::from(env::var_os("HOME").unwrap()).join("Library/Caches/rustc-slots"), PathBuf::from);
    fs::create_dir_all(&dir).unwrap_or_else(|e| fail(&dir, e));
    // A slot is a lock on a file, held by this process alone: it goes back by itself when a build is killed.
    let _slot = loop {
        let free = (1..=slots).find_map(|i: usize| {
            let path = dir.join(i.to_string());
            let f = fs::File::create(&path).unwrap_or_else(|e| fail(&path, e));
            f.try_lock().is_ok().then_some(f)
        });
        if let Some(f) = free { break f }
        thread::sleep(Duration::from_millis(100));
    };
    let status = run.status().unwrap_or_else(|e| fail(run.get_program(), e));
    exit(status.code().unwrap_or_else(|| 128 + status.signal().unwrap_or(1)));
}

/// What a library's build script wrote, in a folder that is the same for every worktree. sccache counts the path of a file a
/// library includes from OUT_DIR, and thiserror has one: it, naga, wgpu and all that use it were compiled again in each
/// worktree (2026-12-24). The folder is named by its contents and compared before use. None: OUT_DIR stays as it is.
fn shared_out() -> Option<PathBuf> {
    let var = |k| env::var_os(k).map(PathBuf::from);
    var("CARGO_MANIFEST_DIR")?.to_str()?.contains("/registry/src/").then_some(())?;
    let read = |dir: &Path| -> Option<Vec<(OsString, Vec<u8>)>> {
        let mut all = Vec::new();
        for f in fs::read_dir(dir).ok()? {
            let f = f.ok()?;
            let m = f.metadata().ok()?;
            if !m.is_file() || m.len() > 1 << 20 { return None } // folders or something big: leave it
            all.push((f.file_name(), fs::read(f.path()).ok()?));
        }
        all.sort();
        Some(all)
    };
    let files = read(&var("OUT_DIR")?).filter(|f| !f.is_empty())?;
    let mut h = DefaultHasher::new();
    files.hash(&mut h);
    let root = var("HOME")?.join("Library/Caches/rustc-slots/out");
    let dir = root.join(format!("{}-{:016x}", env::var("CARGO_PKG_NAME").ok()?, h.finish()));
    if !dir.exists() {
        // Complete or not there: written beside it, then renamed.
        let new = root.join(format!("new-{}", std::process::id()));
        fs::create_dir_all(&new).ok()?;
        for (name, data) in &files { fs::write(new.join(name), data).ok()?; }
        if fs::rename(&new, &dir).is_err() { fs::remove_dir_all(&new).ok(); }
    }
    (read(&dir)? == files).then_some(dir)
}

fn fail(what: impl AsRef<std::ffi::OsStr>, e: std::io::Error) -> ! {
    eprintln!("rustc-slot: {}: {e}", what.as_ref().display());
    exit(1)
}
