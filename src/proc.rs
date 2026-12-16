//! The one place external programs are started. On Windows a console program started by a
//! process without a console (the tray, after it freed its own) opens a new console window
//! unless told not to, so every call site builds its command here instead of `Command::new`.

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn command<S: AsRef<std::ffi::OsStr>>(program: S) -> std::process::Command {
    #[allow(unused_mut)]
    let mut c = std::process::Command::new(program);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, CREATE_NO_WINDOW);
    c
}

/// For a child that outlives the call and talks to nobody (a window). Its std handles are null
/// rather than inherited: a resident process that freed its console has none to give, and
/// Windows then refuses the spawn with os error 50.
#[cfg(feature = "gui")]
pub fn detached_command<S: AsRef<std::ffi::OsStr>>(program: S) -> std::process::Command {
    use std::process::Stdio;
    let mut c = command(program);
    c.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    c
}

pub fn tokio_command<S: AsRef<std::ffi::OsStr>>(program: S) -> tokio::process::Command {
    #[allow(unused_mut)]
    let mut c = tokio::process::Command::new(program);
    #[cfg(windows)]
    c.creation_flags(CREATE_NO_WINDOW); // tokio's own inherent method
    c
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "gui")]
    #[test]
    fn detached_command_keeps_program_and_args() {
        let mut c = super::detached_command("prog");
        c.arg("__settings");
        assert_eq!(c.get_program(), "prog");
        assert_eq!(c.get_args().collect::<Vec<_>>(), ["__settings"]);
    }

    /// A call site that builds its own `Command` would pop a console window on Windows.
    #[test]
    fn no_call_site_bypasses_the_helpers() {
        fn scan(dir: &std::path::Path, hits: &mut Vec<String>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    scan(&p, hits);
                } else if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("proc.rs") {
                    let s = std::fs::read_to_string(&p).unwrap();
                    if s.contains("Command::new(") {
                        hits.push(p.display().to_string());
                    }
                }
            }
        }
        let mut hits = vec![];
        scan(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut hits,
        );
        assert!(hits.is_empty(), "use crate::proc: {hits:?}");
    }
}
