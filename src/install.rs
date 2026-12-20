//! `runpool install` / `runpool uninstall`: put the executable where a per-user install
//! lives, put it on `PATH`, register the resident process, and undo all of that.
//!
//! No step needs administrator rights. The steps that already have a command (`service`,
//! `doctor`, `open`) are run as that command from the installed copy: the service
//! registration records `current_exe`, so it has to be the copy that stays.

use crate::{auth, config, pathenv, runtime};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Stdio;

pub const EXE_NAME: &str = if cfg!(windows) {
    "runpool.exe"
} else {
    "runpool"
};

/// `%LOCALAPPDATA%\runpool\bin` or `~/.local/bin`.
fn bin_dir() -> Result<PathBuf> {
    if cfg!(windows) {
        let d = dirs::data_local_dir().context("cannot determine %LOCALAPPDATA%")?;
        Ok(d.join("runpool").join("bin"))
    } else {
        let h = dirs::home_dir().context("cannot determine $HOME")?;
        Ok(h.join(".local").join("bin"))
    }
}

/// Run `exe args...` to completion with its output shown (in `--json` mode its stdout is
/// dropped, so ours stays JSON only). Returns whether it succeeded.
pub fn run_child(exe: &Path, args: &[&str], json: bool) -> Result<bool> {
    let mut c = crate::proc::command(exe);
    c.args(args).stderr(Stdio::inherit());
    if !json {
        c.stdout(Stdio::inherit());
    }
    let status = c
        .status()
        .with_context(|| format!("cannot run {}", exe.display()))?;
    Ok(status.success())
}

fn same_file(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// Copy `me` to `dest` through a temporary name, so a running `dest` is never half-written.
fn copy_exe(me: &Path, dest: &Path) -> Result<()> {
    let tmp = dest.with_extension("new");
    std::fs::copy(me, &tmp).with_context(|| format!("cannot copy to {}", tmp.display()))?;
    #[cfg(unix)]
    std::fs::set_permissions(&tmp, std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
    std::fs::rename(&tmp, dest).with_context(|| format!("cannot replace {}", dest.display()))
}

pub fn install(json: bool) -> Result<(Value, String)> {
    let me = std::env::current_exe().context("cannot locate this executable")?;
    let dir = bin_dir()?;
    let dest = dir.join(EXE_NAME);
    std::fs::create_dir_all(&dir).with_context(|| format!("cannot create {}", dir.display()))?;
    let mut lines = Vec::new();
    if same_file(&me, &dest) {
        lines.push(format!("{} is already in place", dest.display()));
    } else {
        copy_exe(&me, &dest)?;
        lines.push(format!("installed {}", dest.display()));
    }
    lines.push(pathenv::add(&dir)?);

    if !run_child(&dest, &["service", "install"], json)? {
        bail!("`service install` failed");
    }
    if !run_child(&dest, &["service", "start"], json)? {
        bail!("`service start` failed");
    }
    // A missing Docker or Podman is shown, not installed, and does not fail the install.
    run_child(&dest, &["doctor"], json)?;

    if cfg!(target_os = "linux") {
        lines.push(
            "next: `runpool repo add <owner/name>`, then `runpool token set <owner/name>`".into(),
        );
        lines.push(
            "to keep running after logout: `loginctl enable-linger \"$USER\"` (not run for you)"
                .into(),
        );
    } else if let Err(e) = crate::proc::command(&dest).arg("open").spawn() {
        lines.push(format!(
            "could not open the settings window: {e}; run `runpool open`"
        ));
    }
    Ok((json!({"executable": dest}), lines.join("\n")))
}

/// Remove `path` if it is there; reports whether it was.
fn remove_dir_if_present(path: &Path) -> Result<bool> {
    match std::fs::remove_dir_all(path) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e).with_context(|| format!("cannot remove {}", path.display())),
    }
}

/// Keychain keys `--purge` deletes: one per configured repository, and `default`.
fn token_keys(config_file: Option<&Path>) -> Vec<String> {
    let repos: Vec<String> = config_file
        .and_then(|p| config::Config::load(p).ok())
        .map(|c| {
            c.repos
                .iter()
                .filter_map(|r| r.repo.clone().or(r.org.clone()))
                .collect()
        })
        .unwrap_or_default();
    repos
        .iter()
        .map(|r| auth::key_for(Some(r)))
        .chain([auth::key_for(None)])
        .collect()
}

fn purge(lines: &mut Vec<String>) -> Result<()> {
    use auth::CredentialStore;
    let keys = token_keys(config::config_path().as_deref());
    for key in keys {
        // No keychain at all (headless Linux) is normal: those tokens are in tokens.json.
        if let Ok(true) = auth::KeyringStore.delete(&key) {
            lines.push(format!("deleted keychain item {key}"));
        }
    }
    for dir in [auth::config_dir()?, runtime::RuntimeFiles::default_dir()?] {
        match remove_dir_if_present(&dir) {
            Ok(true) => lines.push(format!("deleted {}", dir.display())),
            Ok(false) => {}
            // On Windows the running executable's folder cannot go while it runs.
            Err(e) => lines.push(format!("warning: {e:#}")),
        }
    }
    Ok(())
}

pub fn uninstall(purge_data: bool, json: bool) -> Result<(Value, String)> {
    let me = std::env::current_exe().context("cannot locate this executable")?;
    let dir = bin_dir()?;
    let dest = dir.join(EXE_NAME);
    let mut lines = Vec::new();
    // The resident process is registered from the installed copy; ask that one.
    let tool = if dest.is_file() {
        dest.clone()
    } else {
        me.clone()
    };
    for sub in ["stop", "uninstall"] {
        if !run_child(&tool, &["service", sub], json)? {
            lines.push(format!("warning: `service {sub}` failed; continuing"));
        }
    }
    lines.push(pathenv::remove(&dir)?);

    // Read before anything is deleted: they say what is left behind.
    let config_dir = auth::config_dir()?;
    let data_dir = runtime::RuntimeFiles::default_dir()?;
    if purge_data {
        purge(&mut lines)?;
    }
    if same_file(&me, &dest) {
        self_replace::self_delete().context("cannot delete the running executable")?;
        lines.push(format!("deleted {}", dest.display()));
    } else if dest.is_file() {
        std::fs::remove_file(&dest).with_context(|| format!("cannot delete {}", dest.display()))?;
        lines.push(format!("deleted {}", dest.display()));
    }
    if !purge_data {
        lines.push(format!(
            "kept: settings in {}, runtime files in {}, and the stored tokens (OS keychain items `runpool/...`, or tokens.json in the settings directory); `runpool uninstall --purge` deletes them",
            config_dir.display(),
            data_dir.display()
        ));
    }
    Ok((json!({"purged": purge_data}), lines.join("\n")))
}
