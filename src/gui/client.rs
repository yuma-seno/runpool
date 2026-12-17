//! Blocking [`ApiClient`] for the settings window. It runs on the worker thread, never on the
//! UI thread. The endpoint and the key are read from the runtime files (the same ones the CLI
//! client uses) on every call, so a resident process that was restarted is found again; the
//! config file is never read.

use crate::runtime::RuntimeFiles;
use crate::settings_model::{ApiClient, Method, Request, NOT_RUNNING};
use serde_json::Value;
use std::time::Duration;

pub struct UreqClient {
    files: RuntimeFiles,
    agent: ureq::Agent,
}

impl UreqClient {
    pub fn new(files: RuntimeFiles) -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(10))
            .build();
        Self { files, agent }
    }
}

impl ApiClient for UreqClient {
    fn send(&self, req: &Request) -> Result<Value, String> {
        // A missing file means no resident process, whatever the reason it is missing.
        let port = self
            .files
            .read_endpoint()
            .map_err(|_| NOT_RUNNING.to_string())?
            .port;
        let key = self.files.read_key().map_err(|_| NOT_RUNNING.to_string())?;
        let method = match req.method {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Delete => "DELETE",
        };
        let call = self
            .agent
            .request(method, &format!("http://127.0.0.1:{port}{}", req.path))
            .set("Authorization", &format!("Bearer {key}"));
        let result = match &req.body {
            Some(b) => call.send_json(b),
            None => call.call(),
        };
        match result {
            // An empty body (e.g. 204) is a success with nothing to parse.
            Ok(resp) => Ok(resp.into_json().unwrap_or(Value::Null)),
            Err(ureq::Error::Status(401, _)) => {
                Err("the runpool resident process rejected the API key".into())
            }
            Err(ureq::Error::Status(code, resp)) => {
                let v: Value = resp.into_json().unwrap_or(Value::Null);
                let msg = v["error"]["message"].as_str().unwrap_or("request failed");
                Err(format!("{msg} (HTTP {code})"))
            }
            // The files outlived a crashed process.
            Err(ureq::Error::Transport(t)) if t.kind() == ureq::ErrorKind::ConnectionFailed => {
                Err(NOT_RUNNING.into())
            }
            Err(ureq::Error::Transport(t)) => Err(t.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::Endpoint;
    use serde_json::json;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn files_for(port: u16) -> (tempfile::TempDir, RuntimeFiles) {
        let dir = tempfile::tempdir().unwrap();
        let files = RuntimeFiles::new(dir.path().to_path_buf());
        files.write_key().unwrap();
        files.write_endpoint(&Endpoint { port, pid: 1 }).unwrap();
        (dir, files)
    }

    fn request_complete(raw: &[u8]) -> bool {
        let text = String::from_utf8_lossy(raw);
        let Some((head, body)) = text.split_once("\r\n\r\n") else {
            return false;
        };
        let len = head
            .lines()
            .find_map(|l| {
                l.to_ascii_lowercase()
                    .strip_prefix("content-length:")
                    .map(|v| v.trim().parse::<usize>().unwrap())
            })
            .unwrap_or(0);
        body.len() >= len
    }

    /// Serve one canned response and return the raw request that came in.
    fn serve_once(reply: &'static str) -> (u16, std::thread::JoinHandle<String>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let h = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            // Headers and body may arrive in separate segments: read until the body is whole.
            let mut raw = Vec::new();
            let mut buf = [0u8; 4096];
            while !request_complete(&raw) {
                let n = s.read(&mut buf).unwrap();
                assert!(n > 0, "connection closed before the request was complete");
                raw.extend_from_slice(&buf[..n]);
            }
            s.write_all(reply.as_bytes()).unwrap();
            String::from_utf8_lossy(&raw).into_owned()
        });
        (port, h)
    }

    fn put(path: &str) -> Request {
        Request {
            method: Method::Put,
            path: path.into(),
            body: Some(json!({"token": "t"})),
            secret: true,
        }
    }

    #[test]
    fn sends_the_key_and_body_and_parses_the_reply() {
        let (port, server) = serve_once(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 11\r\nconnection: close\r\n\r\n{\"ok\":true}\n",
        );
        let (dir, files) = files_for(port);
        let key = files.read_key().unwrap();
        let v = UreqClient::new(files).send(&put("/v1/repos/o/a/token"));
        assert_eq!(v, Ok(json!({"ok": true})));
        let raw = server.join().unwrap();
        assert!(raw.starts_with("PUT /v1/repos/o/a/token HTTP/1.1"), "{raw}");
        assert!(raw.contains(&format!("Bearer {key}")), "{raw}");
        assert!(raw.contains("{\"token\":\"t\"}"), "{raw}");
        drop(dir);
    }

    #[test]
    fn api_errors_carry_the_daemon_message() {
        let (port, server) = serve_once(
            "HTTP/1.1 409 Conflict\r\ncontent-type: application/json\r\ncontent-length: 41\r\nconnection: close\r\n\r\n{\"error\":{\"code\":\"x\",\"message\":\"exists\"}}",
        );
        let (_dir, files) = files_for(port);
        let e = UreqClient::new(files).send(&put("/v1/repos")).unwrap_err();
        server.join().unwrap();
        assert_eq!(e, "exists (HTTP 409)");
    }

    #[test]
    fn no_files_or_no_listener_means_not_running() {
        let dir = tempfile::tempdir().unwrap();
        let c = UreqClient::new(RuntimeFiles::new(dir.path().to_path_buf()));
        assert_eq!(c.send(&put("/v1/repos")), Err(NOT_RUNNING.into()));
        // Stale files: a port nothing listens on.
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let (_d, files) = files_for(port);
        assert_eq!(
            UreqClient::new(files).send(&put("/v1/repos")),
            Err(NOT_RUNNING.into())
        );
    }
}
