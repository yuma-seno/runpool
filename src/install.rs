//! `runpool install` / `runpool uninstall`: put the executable where a per-user install
//! lives, put it on `PATH`, register the resident process, and undo all of that.
//!
//! No step needs administrator rights. The steps that already have a command (`service`,
//! `doctor`, `open`) are run as that command from the installed copy: the service
//! registration records `current_exe`, so it has to be the copy that stays.

use crate::{auth, config, holders, pathenv, runtime, service};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::runtime::Handle;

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
    std::fs::rename(&tmp, dest)
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
        .with_context(|| format!("cannot replace {}", dest.display()))
}

/// What replacing the executable asks of the running system.
trait System {
    /// Run `exe args...`; returns whether it succeeded.
    fn run(&self, exe: &Path, args: &[&str]) -> Result<bool>;
    /// PIDs of the other processes running `exe`.
    fn running(&self, exe: &Path) -> std::io::Result<Vec<u32>>;
    fn terminate(&self, pid: u32);
    /// Whether the resident process answers.
    fn resident_answers(&self) -> bool;
    /// Wait a moment before asking again.
    fn pause(&self);
}

struct Host<'a> {
    rt: &'a Handle,
    json: bool,
}

impl System for Host<'_> {
    fn run(&self, exe: &Path, args: &[&str]) -> Result<bool> {
        run_child(exe, args, self.json)
    }
    fn running(&self, exe: &Path) -> std::io::Result<Vec<u32>> {
        holders::running(exe)
    }
    fn terminate(&self, pid: u32) {
        holders::terminate(pid)
    }
    fn resident_answers(&self) -> bool {
        // Bounded: a stale endpoint file can name a port that accepts and never replies.
        self.rt.block_on(async {
            let probe = tokio::time::timeout(Duration::from_secs(1), service::probe_running());
            probe.await.unwrap_or(false)
        })
    }
    fn pause(&self) {
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// How often the started resident is asked before `doctor` runs regardless.
const ANSWER_ATTEMPTS: usize = 60;

/// Register the installed executable, start it and show what `doctor` finds.
fn bring_up(system: &dyn System, dest: &Path) -> Result<()> {
    if !system.run(dest, &["service", "install"])? {
        bail!("`service install` failed");
    }
    if !system.run(dest, &["service", "start"])? {
        bail!("`service start` failed");
    }
    // `service start` returns before the resident listens, and `doctor` would report it as
    // not running.
    for _ in 0..ANSWER_ATTEMPTS {
        if system.resident_answers() {
            break;
        }
        system.pause();
    }
    // A missing Docker or Podman is shown, not installed, and does not fail the install.
    system.run(dest, &["doctor"])?;
    Ok(())
}

/// Terminate everything still running `exe` (the settings window, say), or say what remains.
fn release(system: &dyn System, exe: &Path) -> Result<()> {
    let list = || {
        system
            .running(exe)
            .context("cannot list the running processes")
    };
    for pid in list()? {
        system.terminate(pid);
    }
    let left: Vec<String> = list()?.iter().map(|p| format!("PID {p}")).collect();
    if !left.is_empty() {
        bail!(
            "cannot replace {0}: still in use by {1} (running {0}); end it and run the install again",
            exe.display(),
            left.join(", ")
        );
    }
    Ok(())
}

/// Put `me` at `dest` and run `then`. The resident process and everything else running `dest`
/// is stopped first; if anything fails after that, a resident that `was_running` is started
/// again.
fn replace(
    system: &dyn System,
    me: &Path,
    dest: &Path,
    was_running: bool,
    then: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let swap = || {
        if same_file(me, dest) {
            // Nothing to replace. `runpool update` gets here while itself running `dest`.
            return then();
        }
        // `me`, not `dest`: the installed copy may be too old to stop itself properly. A
        // failure is not fatal, since `release` ends whatever is left.
        if was_running && !system.run(me, &["service", "stop"])? {
            eprintln!("warning: `service stop` failed; continuing");
        }
        release(system, dest)?;
        copy_exe(me, dest)?;
        then()
    };
    swap().map_err(|e| {
        // The logon entry and its program must agree, so start the installed copy if any.
        let exe = if dest.is_file() { dest } else { me };
        if !was_running || matches!(system.run(exe, &["service", "start"]), Ok(true)) {
            return e;
        }
        e.context("the resident process was stopped and could not be started again (run `runpool service start`)")
    })
}

/// `was_running`: whether the resident process answered before anything was touched.
pub fn install(was_running: bool, rt: &Handle, json: bool) -> Result<(Value, String)> {
    let me = std::env::current_exe().context("cannot locate this executable")?;
    let dir = bin_dir()?;
    let dest = dir.join(EXE_NAME);
    std::fs::create_dir_all(&dir).with_context(|| format!("cannot create {}", dir.display()))?;
    let mut lines = vec![if same_file(&me, &dest) {
        format!("{} is already in place", dest.display())
    } else {
        format!("installed {}", dest.display())
    }];
    let host = Host { rt, json };
    replace(&host, &me, &dest, was_running, || {
        lines.push(pathenv::add(&dir)?);
        bring_up(&host, &dest)
    })?;

    if cfg!(target_os = "linux") {
        lines.push(
            "next: `runpool repo add <owner/name>`, then `runpool token set <owner/name>`".into(),
        );
        lines.push(
            "to keep running after logout: `loginctl enable-linger \"$USER\"` (not run for you)"
                .into(),
        );
    } else if let Err(e) = crate::proc::spawn_detached(&dest, "open") {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    /// Records what was asked of the system; `holders` run `dest` until terminated.
    #[derive(Default)]
    struct Fake {
        calls: RefCell<Vec<String>>,
        holders: RefCell<Vec<u32>>,
        unkillable: Vec<u32>,
        stop_fails: bool,
        /// How many times the resident stays silent before it answers.
        silent_for: Cell<usize>,
    }

    impl System for Fake {
        fn run(&self, exe: &Path, args: &[&str]) -> Result<bool> {
            let name = exe.file_name().unwrap().to_string_lossy().into_owned();
            let installed = std::fs::read_to_string(exe).unwrap_or_default();
            self.calls
                .borrow_mut()
                .push(format!("{name}({installed}) {}", args.join(" ")));
            Ok(!(self.stop_fails && args == ["service", "stop"]))
        }
        fn running(&self, _exe: &Path) -> std::io::Result<Vec<u32>> {
            Ok(self.holders.borrow().clone())
        }
        fn terminate(&self, pid: u32) {
            self.calls.borrow_mut().push(format!("terminate {pid}"));
            if !self.unkillable.contains(&pid) {
                self.holders.borrow_mut().retain(|p| *p != pid);
            }
        }
        fn resident_answers(&self) -> bool {
            let left = self.silent_for.get();
            if left == 0 {
                self.calls.borrow_mut().push("answered".into());
                return true;
            }
            self.silent_for.set(left - 1);
            false
        }
        fn pause(&self) {}
    }

    struct Files {
        _dir: tempfile::TempDir,
        me: PathBuf,
        dest: PathBuf,
    }

    fn files() -> Files {
        let dir = tempfile::tempdir().unwrap();
        let (me, dest) = (dir.path().join("new-exe"), dir.path().join("installed"));
        std::fs::write(&me, "new").unwrap();
        std::fs::write(&dest, "old").unwrap();
        Files {
            _dir: dir,
            me,
            dest,
        }
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn the_resident_and_its_children_are_stopped_before_the_executable_is_replaced() {
        let f = files();
        let system = Fake {
            holders: RefCell::new(vec![7]),
            ..Fake::default()
        };
        replace(&system, &f.me, &f.dest, true, || Ok(())).unwrap();
        assert_eq!(
            *system.calls.borrow(),
            ["new-exe(new) service stop", "terminate 7"]
        );
        assert_eq!(read(&f.dest), "new");
    }

    #[test]
    fn a_failed_stop_still_ends_the_processes_and_replaces() {
        let f = files();
        let system = Fake {
            holders: RefCell::new(vec![7]),
            stop_fails: true,
            ..Fake::default()
        };
        replace(&system, &f.me, &f.dest, true, || Ok(())).unwrap();
        assert!(system.calls.borrow().contains(&"terminate 7".to_string()));
        assert_eq!(read(&f.dest), "new");
    }

    #[test]
    fn a_process_that_cannot_be_ended_is_named_and_the_old_resident_comes_back() {
        let f = files();
        let system = Fake {
            holders: RefCell::new(vec![7]),
            unkillable: vec![7],
            ..Fake::default()
        };
        let e = replace(&system, &f.me, &f.dest, true, || Ok(())).unwrap_err();
        let message = format!("{e:#}");
        assert!(message.contains("PID 7"), "{message}");
        assert!(message.contains(&f.dest.display().to_string()), "{message}");
        assert_eq!(read(&f.dest), "old");
        assert_eq!(
            system.calls.borrow().last().unwrap(),
            "installed(old) service start"
        );
    }

    #[test]
    fn a_failure_after_the_replacement_starts_the_resident_again() {
        let f = files();
        let system = Fake::default();
        replace(&system, &f.me, &f.dest, true, || bail!("boom")).unwrap_err();
        assert_eq!(
            system.calls.borrow().last().unwrap(),
            "installed(new) service start"
        );
    }

    #[test]
    fn a_resident_that_was_not_running_is_neither_stopped_nor_started_on_failure() {
        let f = files();
        let system = Fake::default();
        replace(&system, &f.me, &f.dest, false, || bail!("boom")).unwrap_err();
        assert!(system.calls.borrow().is_empty());
    }

    #[test]
    fn nothing_is_stopped_when_the_executable_is_already_in_place() {
        let f = files();
        let system = Fake {
            holders: RefCell::new(vec![7]),
            ..Fake::default()
        };
        replace(&system, &f.dest, &f.dest, true, || Ok(())).unwrap();
        assert!(system.calls.borrow().is_empty());
    }

    #[test]
    fn doctor_runs_only_once_the_started_resident_answers() {
        let f = files();
        let system = Fake {
            silent_for: Cell::new(3),
            ..Fake::default()
        };
        bring_up(&system, &f.dest).unwrap();
        assert_eq!(
            *system.calls.borrow(),
            [
                "installed(old) service install",
                "installed(old) service start",
                "answered",
                "installed(old) doctor"
            ]
        );
    }

    #[test]
    fn a_resident_that_never_answers_still_gets_doctor_to_say_so() {
        let f = files();
        let system = Fake {
            silent_for: Cell::new(usize::MAX),
            ..Fake::default()
        };
        bring_up(&system, &f.dest).unwrap();
        assert_eq!(
            system.calls.borrow().last().unwrap(),
            "installed(old) doctor"
        );
    }
}
