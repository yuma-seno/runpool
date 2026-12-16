//! Calls the resident process's API. CLI commands use this and fall back to editing the
//! config file when it reports [`ClientError::NotRunning`].

// The CLI subcommands that call this are separate issues; the resident start-up uses it today.
#![allow(dead_code)]

use crate::runtime::RuntimeFiles;
use serde_json::Value;
use std::fmt;
use std::time::Duration;

#[derive(Debug)]
pub enum ClientError {
    /// No key/port file, or nothing is listening where the file says.
    NotRunning,
    /// The daemon answered 401: the key file is stale or not ours.
    Unauthorized,
    /// The daemon answered with an error body (`{"error": {...}}`).
    Api {
        status: u16,
        code: String,
        message: String,
    },
    Other(String),
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRunning => write!(f, "the runpool resident process is not running"),
            Self::Unauthorized => write!(f, "the runpool resident process rejected the API key"),
            Self::Api {
                status,
                code,
                message,
            } => write!(f, "{message} ({code}, HTTP {status})"),
            Self::Other(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for ClientError {}

/// How a [`DaemonClient::stop`] ended.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Stopped {
    /// The process drained and exited on the first request.
    Drained,
    /// It only exited after a forced request (busy runners were stopped).
    Forced,
    /// It still answers.
    Alive,
}

pub struct DaemonClient {
    base: String,
    key: String,
    http: reqwest::Client,
}

impl DaemonClient {
    pub fn new(port: u16, key: String) -> Result<Self, ClientError> {
        let http = reqwest::Client::builder()
            .no_proxy()
            .build()
            .map_err(|e| ClientError::Other(e.to_string()))?;
        Ok(Self {
            base: format!("http://127.0.0.1:{port}"),
            key,
            http,
        })
    }

    /// Read the endpoint and key files; `NotRunning` when either is missing.
    pub fn locate(files: &RuntimeFiles) -> Result<Self, ClientError> {
        let ep = files.read_endpoint().map_err(|_| ClientError::NotRunning)?;
        let key = files.read_key().map_err(|_| ClientError::NotRunning)?;
        Self::new(ep.port, key)
    }

    pub async fn request(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, ClientError> {
        let mut req = self
            .http
            .request(method, format!("{}{path}", self.base))
            .bearer_auth(&self.key);
        if let Some(b) = body {
            req = req.json(b);
        }
        let resp = req.send().await.map_err(|e| {
            if e.is_connect() {
                // The files outlived a crashed process.
                ClientError::NotRunning
            } else {
                ClientError::Other(e.to_string())
            }
        })?;
        let status = resp.status();
        let v: Value = resp.json().await.unwrap_or(Value::Null);
        if status.is_success() {
            return Ok(v);
        }
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(ClientError::Unauthorized);
        }
        let e = &v["error"];
        Err(ClientError::Api {
            status: status.as_u16(),
            code: e["code"].as_str().unwrap_or("unknown").into(),
            message: e["message"].as_str().unwrap_or("request failed").into(),
        })
    }

    pub async fn get(&self, path: &str) -> Result<Value, ClientError> {
        self.request(reqwest::Method::GET, path, None).await
    }

    pub async fn post(&self, path: &str, body: &Value) -> Result<Value, ClientError> {
        self.request(reqwest::Method::POST, path, Some(body)).await
    }

    pub async fn health(&self) -> Result<Value, ClientError> {
        self.get("/v1/health").await
    }

    /// Stream `tail` lines and then each new log line to `on_line` until the process goes away.
    pub async fn follow_logs(
        &self,
        tail: usize,
        mut on_line: impl FnMut(&str),
    ) -> Result<(), ClientError> {
        let other = |e: reqwest::Error| ClientError::Other(e.to_string());
        let mut resp = self
            .http
            .get(format!("{}/v1/logs?follow=true&tail={tail}", self.base))
            .bearer_auth(&self.key)
            .send()
            .await
            .map_err(|e| {
                if e.is_connect() {
                    ClientError::NotRunning
                } else {
                    other(e)
                }
            })?;
        if resp.status() == reqwest::StatusCode::UNAUTHORIZED {
            return Err(ClientError::Unauthorized);
        }
        if !resp.status().is_success() {
            return Err(ClientError::Other(format!("HTTP {}", resp.status())));
        }
        let mut pending = String::new();
        while let Some(chunk) = resp.chunk().await.map_err(other)? {
            pending.push_str(&String::from_utf8_lossy(&chunk));
            while let Some(i) = pending.find('\n') {
                on_line(&pending[..i]);
                pending.drain(..=i);
            }
        }
        Ok(())
    }

    /// Ask the process to drain and exit, then wait up to `timeout` for it to stop answering.
    /// With `force` a second request (the second Ctrl+C) follows a timeout, with another
    /// `timeout` to exit. An error from the request itself counts as `Alive`: the caller decides
    /// what to do about a process it could not ask.
    pub async fn stop(&self, timeout: Duration, force: bool) -> Stopped {
        if self.post("/v1/shutdown", &Value::Null).await.is_err() {
            return Stopped::Alive;
        }
        if self.wait_gone(timeout).await {
            return Stopped::Drained;
        }
        if force
            && self
                .post("/v1/shutdown", &serde_json::json!({"force": true}))
                .await
                .is_ok()
            && self.wait_gone(timeout).await
        {
            return Stopped::Forced;
        }
        Stopped::Alive
    }

    async fn wait_gone(&self, timeout: Duration) -> bool {
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            if self.health().await.is_err() {
                return true;
            }
            if tokio::time::Instant::now() >= deadline {
                return false;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// Ask the running process to show itself (a second start does this, then exits).
    pub async fn activate(&self) -> Result<Value, ClientError> {
        self.post("/v1/activate", &Value::Null).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::scratch_dir;

    #[tokio::test]
    async fn not_running_without_files() {
        let files = RuntimeFiles::new(scratch_dir("client-none"));
        assert!(matches!(
            DaemonClient::locate(&files),
            Err(ClientError::NotRunning)
        ));
    }

    #[tokio::test]
    async fn not_running_when_files_are_stale() {
        let files = RuntimeFiles::new(scratch_dir("client-stale"));
        // Grab a free port, then close it so nothing listens there.
        let port = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            l.local_addr().unwrap().port()
        };
        files
            .write_endpoint(&crate::runtime::Endpoint { port, pid: 1 })
            .unwrap();
        files.write_key().unwrap();
        let c = DaemonClient::locate(&files).unwrap();
        assert!(matches!(c.health().await, Err(ClientError::NotRunning)));
    }

    #[tokio::test]
    async fn follow_logs_yields_each_line() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = l.local_addr().unwrap().port();
        tokio::spawn(async move {
            let (mut s, _) = l.accept().await.unwrap();
            let mut buf = [0u8; 1024];
            let n = s.read(&mut buf).await.unwrap();
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            assert!(req.starts_with("GET /v1/logs?follow=true&tail=5 "), "{req}");
            s.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\none\ntw")
                .await
                .unwrap();
            s.flush().await.unwrap();
            s.write_all(b"o\n").await.unwrap();
        });
        let c = DaemonClient::new(port, "k".into()).unwrap();
        let mut got = vec![];
        c.follow_logs(5, |l| got.push(l.to_string())).await.unwrap();
        assert_eq!(got, ["one", "two"]);
    }
}
