//! `runpool up` on a Linux with no D-Bus session, where there is no keyring to talk to.
#![cfg(target_os = "linux")]

use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn up_takes_the_token_from_the_file_store() {
    let dir = tempfile::tempdir().unwrap();
    let at = |p: &str| dir.path().join(p);

    std::fs::create_dir_all(at("config/runpool")).unwrap();
    std::fs::write(
        at("config/runpool/tokens.json"),
        r#"{"runpool/default":"file-token"}"#,
    )
    .unwrap();

    // Stands in for GitHub: the token `up` sends is the one it found.
    let github = TcpListener::bind("127.0.0.1:0").unwrap();
    github.set_nonblocking(true).unwrap();
    let api = format!("http://{}", github.local_addr().unwrap());
    std::fs::write(
        at("runpool.toml"),
        format!("engine = \"podman\"\n[[repo]]\nrepo = \"o/r\"\napi_url = \"{api}\"\nisolation = \"custom\"\n"),
    )
    .unwrap();

    std::fs::create_dir(at("bin")).unwrap();
    let engine = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fake-engine.sh");
    std::os::unix::fs::symlink(engine, at("bin/podman")).unwrap();
    let path = std::env::join_paths(
        std::iter::once(at("bin")).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();

    let mut up = Command::new(env!("CARGO_BIN_EXE_runpool"))
        .arg("--config")
        .arg(at("runpool.toml"))
        .arg("up")
        .env("PATH", path)
        .env("HOME", dir.path())
        .env("XDG_CONFIG_HOME", at("config"))
        // Unset is not "no D-Bus": zbus then tries /run/user/<uid>/bus, the real session.
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            format!("unix:path={}", at("no-bus").display()),
        )
        .env_remove("GITHUB_TOKEN")
        .stdout(Stdio::null())
        .stderr(std::fs::File::create(at("stderr")).unwrap())
        .spawn()
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(30);
    let request = loop {
        match github.accept() {
            Ok((mut conn, _)) => {
                conn.set_nonblocking(false).unwrap();
                let mut head = Vec::new();
                let mut buf = [0; 1024];
                while !head.windows(4).any(|w| w == b"\r\n\r\n") {
                    let n = conn.read(&mut buf).unwrap();
                    assert_ne!(n, 0, "request cut short");
                    head.extend_from_slice(&buf[..n]);
                }
                let _ = conn.write_all(b"HTTP/1.1 500 x\r\ncontent-length: 0\r\n\r\n");
                break Some(String::from_utf8_lossy(&head).to_lowercase());
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {}
            Err(e) => panic!("accept: {e}"),
        }
        if up.try_wait().unwrap().is_some() || Instant::now() > deadline {
            break None;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let _ = up.kill();
    let _ = up.wait();

    let stderr = std::fs::read_to_string(at("stderr")).unwrap();
    let request = request.unwrap_or_else(|| panic!("`up` never called GitHub:\n{stderr}"));
    assert!(
        request.contains("authorization: bearer file-token"),
        "{request}"
    );
    assert!(!stderr.contains("panicked"), "{stderr}");
}
