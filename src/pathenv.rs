//! Putting the install directory on the user's `PATH`, and taking it off again.
//!
//! Windows edits `HKCU\Environment\Path` and keeps the value's registry type: rewriting it
//! as `REG_SZ` (what `[Environment]::SetEnvironmentVariable` does) would stop `%VAR%` entries
//! from expanding. macOS and Linux append one marked line to the shell rc files that exist;
//! the marker is how `uninstall` finds exactly the line it added.

use anyhow::Result;
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;

/// Trailing comment on the line `install` appends to an rc file.
#[cfg(unix)]
pub const RC_MARKER: &str = "# added by runpool";

/// The rc files considered, in `$HOME`. Only those that already exist are touched.
#[cfg(unix)]
const RC_FILES: [&str; 3] = [".zshrc", ".bashrc", ".profile"];

/// The line `install` appends for `dir`.
#[cfg(unix)]
pub fn rc_line(dir: &Path) -> String {
    format!("export PATH=\"{}:$PATH\" {RC_MARKER}", dir.display())
}

/// `content` with the marked line appended, or `None` when it already has one.
#[cfg(unix)]
pub fn rc_add(content: &str, dir: &Path) -> Option<String> {
    if content.lines().any(|l| l.contains(RC_MARKER)) {
        return None;
    }
    let mut out = content.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&rc_line(dir));
    out.push('\n');
    Some(out)
}

/// `content` without the marked lines (and nothing else), or `None` when there are none.
#[cfg(unix)]
pub fn rc_remove(content: &str) -> Option<String> {
    if !content.lines().any(|l| l.contains(RC_MARKER)) {
        return None;
    }
    Some(
        content
            .split_inclusive('\n')
            .filter(|l| !l.contains(RC_MARKER))
            .collect(),
    )
}

#[cfg(unix)]
pub fn on_path(dir: &Path, path_var: Option<&std::ffi::OsStr>) -> bool {
    path_var.is_some_and(|p| std::env::split_paths(p).any(|e| e == dir))
}

/// Append the marked line to the rc files under `home`; returns the files changed.
#[cfg(unix)]
pub fn add_to_rc_files(home: &Path, dir: &Path) -> Result<Vec<PathBuf>> {
    let mut changed = Vec::new();
    for name in RC_FILES {
        let path = home.join(name);
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        if let Some(new) = rc_add(&content, dir) {
            std::fs::write(&path, new)?;
            changed.push(path);
        }
    }
    Ok(changed)
}

/// Remove the marked lines from the rc files under `home`; returns the files changed.
#[cfg(unix)]
pub fn remove_from_rc_files(home: &Path) -> Result<Vec<PathBuf>> {
    let mut changed = Vec::new();
    for name in RC_FILES {
        let path = home.join(name);
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        if let Some(new) = rc_remove(&content) {
            std::fs::write(&path, new)?;
            changed.push(path);
        }
    }
    Ok(changed)
}

/// A `Path` registry value: its text, and whether it is `REG_EXPAND_SZ` (else `REG_SZ`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub struct PathValue {
    pub text: String,
    pub expand: bool,
}

#[cfg_attr(not(windows), allow(dead_code))]
fn same_entry(a: &str, b: &str) -> bool {
    a.trim_end_matches('\\')
        .eq_ignore_ascii_case(b.trim_end_matches('\\'))
}

/// `current` with `dir` appended, or `None` when it is already an entry. An absent value
/// becomes `REG_EXPAND_SZ`, the type Windows itself uses for `Path`; an existing one keeps its type.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn win_path_add(current: Option<PathValue>, dir: &str) -> Option<PathValue> {
    let Some(cur) = current else {
        return Some(PathValue {
            text: dir.to_string(),
            expand: true,
        });
    };
    if cur.text.split(';').any(|e| same_entry(e, dir)) {
        return None;
    }
    let text = if cur.text.is_empty() || cur.text.ends_with(';') {
        format!("{}{dir}", cur.text)
    } else {
        format!("{};{dir}", cur.text)
    };
    Some(PathValue {
        text,
        expand: cur.expand,
    })
}

/// `current` without the entries equal to `dir`, or `None` when there are none.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn win_path_remove(current: &PathValue, dir: &str) -> Option<PathValue> {
    if !current.text.split(';').any(|e| same_entry(e, dir)) {
        return None;
    }
    let text = current
        .text
        .split(';')
        .filter(|e| !same_entry(e, dir))
        .collect::<Vec<_>>()
        .join(";");
    Some(PathValue {
        text,
        expand: current.expand,
    })
}

#[cfg(windows)]
mod registry {
    use super::PathValue;
    use anyhow::{bail, Context, Result};
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_EXPAND_SZ, REG_SZ};
    use winreg::{RegKey, RegValue};

    fn env_key() -> Result<RegKey> {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags("Environment", KEY_READ | KEY_WRITE)
            .context("cannot open HKCU\\Environment")
    }

    fn read(key: &RegKey) -> Result<Option<PathValue>> {
        let raw = match key.get_raw_value("Path") {
            Ok(v) => v,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e).context("cannot read HKCU\\Environment\\Path"),
        };
        let expand = match raw.vtype {
            REG_EXPAND_SZ => true,
            REG_SZ => false,
            other => bail!("HKCU\\Environment\\Path has unexpected type {other:?}"),
        };
        let units: Vec<u16> = raw
            .bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        Ok(Some(PathValue {
            text: String::from_utf16_lossy(&units)
                .trim_end_matches('\0')
                .to_string(),
            expand,
        }))
    }

    fn write(key: &RegKey, v: &PathValue) -> Result<()> {
        let bytes = v
            .text
            .encode_utf16()
            .chain(std::iter::once(0))
            .flat_map(u16::to_le_bytes)
            .collect();
        let raw = RegValue {
            bytes,
            vtype: if v.expand { REG_EXPAND_SZ } else { REG_SZ },
        };
        key.set_raw_value("Path", &raw)
            .context("cannot write HKCU\\Environment\\Path")
    }

    /// Tell running programs (Explorer, new terminals) that the environment changed.
    fn broadcast() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
        };
        let env: Vec<u16> = "Environment".encode_utf16().chain(Some(0)).collect();
        let mut result = 0usize;
        // SAFETY: `env` is a NUL-terminated UTF-16 string that outlives the call, as
        // WM_SETTINGCHANGE requires for its lParam.
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0,
                env.as_ptr() as isize,
                SMTO_ABORTIFHUNG,
                5000,
                &mut result,
            );
        }
    }

    pub fn add(dir: &str) -> Result<bool> {
        let key = env_key()?;
        let Some(new) = super::win_path_add(read(&key)?, dir) else {
            return Ok(false);
        };
        write(&key, &new)?;
        broadcast();
        Ok(true)
    }

    pub fn remove(dir: &str) -> Result<bool> {
        let key = env_key()?;
        let Some(cur) = read(&key)? else {
            return Ok(false);
        };
        let Some(new) = super::win_path_remove(&cur, dir) else {
            return Ok(false);
        };
        write(&key, &new)?;
        broadcast();
        Ok(true)
    }
}

/// Make `dir` reachable through `PATH`. Returns a line for the report.
pub fn add(dir: &Path) -> Result<String> {
    #[cfg(windows)]
    {
        let changed = registry::add(&dir.display().to_string())?;
        Ok(if changed {
            format!(
                "added {} to the user PATH (open a new terminal)",
                dir.display()
            )
        } else {
            format!("{} is already in the user PATH", dir.display())
        })
    }
    #[cfg(unix)]
    {
        if on_path(dir, std::env::var_os("PATH").as_deref()) {
            return Ok(format!("{} is already in PATH", dir.display()));
        }
        let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("cannot determine $HOME"))?;
        let files = add_to_rc_files(&home, dir)?;
        Ok(if files.is_empty() {
            format!(
                "add {} to PATH yourself (no ~/.zshrc, ~/.bashrc or ~/.profile to edit, or already marked)",
                dir.display()
            )
        } else {
            format!(
                "added {} to PATH in {} (open a new terminal)",
                dir.display(),
                files
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
    }
}

/// Undo [`add`]. Returns a line for the report.
pub fn remove(dir: &Path) -> Result<String> {
    #[cfg(windows)]
    {
        let changed = registry::remove(&dir.display().to_string())?;
        Ok(if changed {
            format!("removed {} from the user PATH", dir.display())
        } else {
            "the user PATH had no runpool entry".to_string()
        })
    }
    #[cfg(unix)]
    {
        let _ = dir;
        let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("cannot determine $HOME"))?;
        let files = remove_from_rc_files(&home)?;
        Ok(if files.is_empty() {
            "no shell rc file had a runpool PATH line".to_string()
        } else {
            format!(
                "removed the runpool PATH line from {}",
                files
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    fn dir() -> PathBuf {
        PathBuf::from("/home/u/.local/bin")
    }

    #[cfg(unix)]
    #[test]
    fn rc_add_appends_one_marked_line() {
        let out = rc_add("alias a=b\n", &dir()).unwrap();
        assert_eq!(
            out,
            "alias a=b\nexport PATH=\"/home/u/.local/bin:$PATH\" # added by runpool\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn rc_add_terminates_an_unterminated_last_line() {
        let out = rc_add("alias a=b", &dir()).unwrap();
        assert!(out.starts_with("alias a=b\nexport PATH="));
    }

    #[cfg(unix)]
    #[test]
    fn rc_add_twice_changes_nothing() {
        let once = rc_add("x\n", &dir()).unwrap();
        assert_eq!(rc_add(&once, &dir()), None);
    }

    #[cfg(unix)]
    #[test]
    fn rc_remove_deletes_only_the_marked_line() {
        let content = "export PATH=\"$HOME/bin:$PATH\"\nexport PATH=\"/home/u/.local/bin:$PATH\" # added by runpool\nalias a=b\n";
        assert_eq!(
            rc_remove(content).unwrap(),
            "export PATH=\"$HOME/bin:$PATH\"\nalias a=b\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn rc_remove_undoes_rc_add() {
        let original = "alias a=b\n";
        let added = rc_add(original, &dir()).unwrap();
        assert_eq!(rc_remove(&added).unwrap(), original);
    }

    #[cfg(unix)]
    #[test]
    fn rc_remove_without_a_marked_line_changes_nothing() {
        assert_eq!(rc_remove("export PATH=\"$HOME/.local/bin:$PATH\"\n"), None);
    }

    #[cfg(unix)]
    #[test]
    fn rc_files_are_edited_only_when_they_exist() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join(".bashrc"), "# mine\n").unwrap();
        let changed = add_to_rc_files(home.path(), &dir()).unwrap();
        assert_eq!(changed, vec![home.path().join(".bashrc")]);
        assert!(!home.path().join(".zshrc").exists());
        let removed = remove_from_rc_files(home.path()).unwrap();
        assert_eq!(removed, vec![home.path().join(".bashrc")]);
        assert_eq!(
            std::fs::read_to_string(home.path().join(".bashrc")).unwrap(),
            "# mine\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn on_path_matches_whole_entries() {
        let p = std::env::join_paths(["/usr/bin", "/home/u/.local/bin"]).unwrap();
        assert!(on_path(&dir(), Some(&p)));
        assert!(!on_path(Path::new("/home/u/.local"), Some(&p)));
        assert!(!on_path(&dir(), None));
    }

    fn val(text: &str, expand: bool) -> PathValue {
        PathValue {
            text: text.into(),
            expand,
        }
    }

    #[test]
    fn win_path_add_keeps_the_value_type() {
        let d = r"C:\Users\u\AppData\Local\runpool\bin";
        let expand = win_path_add(Some(val(r"%USERPROFILE%\bin", true)), d).unwrap();
        assert_eq!(expand, val(&format!(r"%USERPROFILE%\bin;{d}"), true));
        let plain = win_path_add(Some(val(r"C:\tools", false)), d).unwrap();
        assert!(!plain.expand);
    }

    #[test]
    fn win_path_add_to_nothing_makes_an_expandable_value() {
        assert_eq!(win_path_add(None, r"C:\r"), Some(val(r"C:\r", true)));
    }

    #[test]
    fn win_path_add_is_idempotent_and_ignores_case_and_trailing_slash() {
        let cur = val(r"C:\a;c:\RUNPOOL\bin\", true);
        assert_eq!(win_path_add(Some(cur), r"C:\runpool\bin"), None);
    }

    #[test]
    fn win_path_add_does_not_double_a_trailing_separator() {
        let out = win_path_add(Some(val(r"C:\a;", true)), r"C:\r").unwrap();
        assert_eq!(out.text, r"C:\a;C:\r");
    }

    #[test]
    fn win_path_remove_drops_only_that_entry_and_keeps_the_type() {
        let cur = val(r"%USERPROFILE%\bin;C:\r;C:\other", true);
        assert_eq!(
            win_path_remove(&cur, r"C:\r").unwrap(),
            val(r"%USERPROFILE%\bin;C:\other", true)
        );
        assert_eq!(win_path_remove(&cur, r"C:\absent"), None);
    }
}
