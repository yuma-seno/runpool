//! Shared pool state, persisted as JSON for `runpool status`.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlotInfo {
    pub slot: usize,
    /// idle | registering | running | draining | backoff | stopped
    pub phase: String,
    pub runner_name: Option<String>,
    pub runner_id: Option<u64>,
    pub since: u64,
    pub consecutive_failures: u32,
    pub completed_jobs: u64,
    pub last_error: Option<String>,
    /// How many `ACTIONS_RESULTS_URL` strings the current runner container's start replaced;
    /// `None` until it reports (or when no cache server is in use). 0 means the cache cannot work.
    #[serde(default)]
    pub results_url_replaced: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateFile {
    pub pid: u32,
    pub started_at: u64,
    pub updated_at: u64,
    pub engine: String,
    pub image: String,
    pub slots: Vec<SlotInfo>,
}

pub struct State {
    path: PathBuf,
    inner: Mutex<StateFile>,
}

impl State {
    pub fn new(path: PathBuf, size: usize, engine: &str, image: &str) -> Self {
        let now = now_secs();
        let slots = (0..size)
            .map(|slot| SlotInfo {
                slot,
                phase: "idle".into(),
                runner_name: None,
                runner_id: None,
                since: now,
                consecutive_failures: 0,
                completed_jobs: 0,
                last_error: None,
                results_url_replaced: None,
            })
            .collect();
        let s = StateFile {
            pid: std::process::id(),
            started_at: now,
            updated_at: now,
            engine: engine.into(),
            image: image.into(),
            slots,
        };
        let st = Self {
            path,
            inner: Mutex::new(s),
        };
        st.flush();
        st
    }

    pub fn update(&self, slot: usize, f: impl FnOnce(&mut SlotInfo)) {
        {
            let mut g = self.inner.lock().unwrap();
            if let Some(s) = g.slots.get_mut(slot) {
                f(s);
                s.since = now_secs();
            }
        }
        self.flush();
    }

    pub fn slots(&self) -> Vec<SlotInfo> {
        self.inner.lock().unwrap().slots.clone()
    }

    pub fn flush(&self) {
        let snapshot = {
            let mut g = self.inner.lock().unwrap();
            g.updated_at = now_secs();
            g.clone()
        };
        if let Err(e) = write_atomic(&self.path, &snapshot) {
            tracing::warn!(error = %e, "could not write state file");
        }
    }
}

fn write_atomic(path: &Path, s: &StateFile) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(s).unwrap())?;
    std::fs::rename(&tmp, path)
}

pub fn read(path: &Path) -> anyhow::Result<StateFile> {
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}

/// A state file not refreshed for this long means the pool is not running.
pub const STALE_SECS: u64 = 30;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_update() {
        let p = std::env::temp_dir().join(format!("runpool-state-{}.json", std::process::id()));
        let st = State::new(p.clone(), 2, "docker", "img");
        st.update(1, |s| {
            s.phase = "running".into();
            s.completed_jobs = 3;
        });
        let f = read(&p).unwrap();
        assert_eq!(f.slots.len(), 2);
        assert_eq!(f.slots[1].phase, "running");
        assert_eq!(f.slots[1].completed_jobs, 3);
        assert_eq!(f.pid, std::process::id());
        std::fs::remove_file(p).ok();
    }
}
