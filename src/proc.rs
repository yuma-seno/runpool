//! The one place external programs are started. On Windows a console program started by a
//! process without a console (the tray, after it freed its own) opens a new console window
//! unless told not to, so every call site builds its command here instead of `Command::new`.
//!
//! All three std handles start out null rather than inherited: a resident process that freed
//! its console has none to give, and Windows then refuses the spawn with os error 50. A caller
//! that needs output asks for `Stdio::piped()` itself.

use std::process::Stdio;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn command<S: AsRef<std::ffi::OsStr>>(program: S) -> std::process::Command {
    let mut c = std::process::Command::new(program);
    c.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, CREATE_NO_WINDOW);
    c
}

/// Start `program arg` and leave it running, holding none of this process's handles.
#[cfg(not(windows))]
pub fn spawn_detached(program: &std::path::Path, arg: &str) -> std::io::Result<()> {
    command(program).arg(arg).spawn().map(drop)
}

/// Start `program arg` and leave it running, holding none of this process's handles.
///
/// Not [`command`]: std lets the child inherit every inheritable handle, whatever its stdio is
/// set to. A long-lived child then keeps the caller's output pipe open, and `irm ... | iex`
/// waits for it. `arg` is passed unquoted.
#[cfg(windows)]
pub fn spawn_detached(program: &std::path::Path, arg: &str) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW,
    };

    let application: Vec<u16> = program.as_os_str().encode_wide().chain([0]).collect();
    let mut line: Vec<u16> = std::iter::once(u16::from(b'"'))
        .chain(program.as_os_str().encode_wide())
        .chain(format!("\" {arg}\0").encode_utf16())
        .collect();
    // SAFETY: both structs are plain data for which all zeroes is valid.
    let mut startup: STARTUPINFOW = unsafe { std::mem::zeroed() };
    startup.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
    let mut process: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: the strings are NUL-terminated and outlive the call, `line` is writable as the
    // call requires, and the null pointers ask for the defaults.
    let ok = unsafe {
        CreateProcessW(
            application.as_ptr(),
            line.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0, // inherit no handles
            CREATE_NO_WINDOW,
            std::ptr::null(),
            std::ptr::null(),
            &startup,
            &mut process,
        )
    };
    if ok == 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: the call succeeded, so both handles are open and ours to close.
    unsafe {
        CloseHandle(process.hThread);
        CloseHandle(process.hProcess);
    }
    Ok(())
}

pub fn tokio_command<S: AsRef<std::ffi::OsStr>>(program: S) -> tokio::process::Command {
    let mut c = tokio::process::Command::new(program);
    c.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    c.creation_flags(CREATE_NO_WINDOW); // tokio's own inherent method
    c
}

#[cfg(test)]
mod tests {
    #[test]
    fn command_keeps_program_and_args() {
        let mut c = super::command("prog");
        c.arg("__settings");
        assert_eq!(c.get_program(), "prog");
        assert_eq!(c.get_args().collect::<Vec<_>>(), ["__settings"]);
    }

    /// Std handles are null unless a caller asks otherwise (the Windows os error 50 cause).
    #[cfg(target_os = "linux")]
    #[test]
    fn std_handles_default_to_null() {
        let out = super::command("sh")
            .args([
                "-c",
                "test \"$(readlink /proc/self/fd/0)\" = /dev/null && echo null-stdin",
            ])
            .output()
            .unwrap();
        assert!(out.status.success());
        // stdout was not requested, so it is null and nothing comes back.
        assert!(out.stdout.is_empty());
        let out = super::command("sh")
            .args([
                "-c",
                "test \"$(readlink /proc/self/fd/0)\" = /dev/null && echo null-stdin",
            ])
            .stdout(std::process::Stdio::piped())
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "null-stdin");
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
