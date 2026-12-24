//! `install.ps1`, run by `pwsh` against a local release. Unix only: the Windows programs it
//! calls are stand-in shell scripts.
#![cfg(unix)]

use sha2::{Digest, Sha256};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

fn script(path: &Path, body: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// Git for Windows puts a GNU tar first on `PATH`, which reads `C:\...` as a remote host.
#[test]
fn another_tar_first_on_path_does_not_stop_the_install() {
    // CI must run this; a developer machine without PowerShell need not.
    if Command::new("pwsh").arg("-v").output().is_err() && std::env::var_os("CI").is_none() {
        eprintln!("skipped: no pwsh");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let at = |p: &str| dir.path().join(p);

    let name = "runpool-v0.0.0-x86_64-pc-windows-msvc";
    script(
        &at(&format!("pkg/{name}/runpool.exe")),
        "echo \"installer ran: $*\"",
    );
    std::fs::create_dir_all(at("release")).unwrap();
    let zip = at(&format!("release/{name}.zip"));
    let packed = Command::new("tar")
        .arg("-czf")
        .arg(&zip)
        .arg("-C")
        .arg(at("pkg"))
        .arg(name)
        .status()
        .unwrap();
    assert!(packed.success());
    let sum = Sha256::digest(std::fs::read(&zip).unwrap());
    std::fs::write(at("release/SHA256SUMS"), format!("{sum:x}  {name}.zip\n")).unwrap();

    script(
        &at("path/tar.exe"),
        "echo 'tar: Cannot connect to C: resolve failed' >&2; exit 1",
    );
    // The tar that ships with Windows. The script hands it `\` separators.
    script(
        &at("windows/System32/tar.exe"),
        r#"p() { printf '%s' "$1" | sed 's#\\#/#g'; }
exec tar -xf "$(p "$2")" -C "$(p "$4")""#,
    );
    std::fs::create_dir_all(at("temp")).unwrap();

    let path = std::env::var("PATH").unwrap();
    let out = Command::new("pwsh")
        .args(["-NoProfile", "-NonInteractive", "-File"])
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("install.ps1"))
        .env("PATH", format!("{}:{path}", at("path").display()))
        .env("SystemRoot", at("windows"))
        .env("TMPDIR", at("temp"))
        .env("RUNPOOL_RELEASE_URL", at("release"))
        .output()
        .unwrap();

    let (stdout, stderr) = (
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    assert!(out.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("installer ran: install"), "{stdout}");
}
