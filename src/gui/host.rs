//! Things the tray needs from the desktop: whether a tray exists, and opening a file.

use std::path::Path;
use std::process::Command;

/// `Err(reason)` when no tray can show the icon, so the resident process runs headless.
///
/// Only Linux can lack one: the tray there is a StatusNotifierItem, which needs a host on the
/// session bus (KDE, XFCE, Cinnamon, or GNOME with the AppIndicator extension). The backend
/// would build the icon without one and show it if a host appears later, which is exactly
/// what a user without a host must not be left with, so the name is checked up front.
pub fn tray_host() -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none() {
            return Err("no graphical session (DISPLAY and WAYLAND_DISPLAY are unset)".into());
        }
        // `busctl` ships with systemd; where it is missing the answer is unknown, not "no".
        let owned = Command::new("busctl")
            .args(["--user", "status", "org.kde.StatusNotifierWatcher"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        if let Ok(s) = owned {
            if !s.success() {
                return Err(
                    "no tray host on the session bus (org.kde.StatusNotifierWatcher); \
                            GNOME needs the AppIndicator/KStatusNotifierItem extension"
                        .into(),
                );
            }
        }
    }
    Ok(())
}

/// Open `path` with the desktop's default program.
pub fn open_path(path: &Path) -> std::io::Result<()> {
    let opener = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut child = Command::new(opener).arg(path).spawn()?;
    // Reap it; the opener may stay around as long as the viewer does.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
