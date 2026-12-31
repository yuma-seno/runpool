//! Files the resident process leaves for its clients: the API key, the port it listens on and
//! the single-instance lock. They live in one per-user directory, never in the config dir.

use anyhow::{Context, Result};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Endpoint {
    pub port: u16,
    pub pid: u32,
}

#[derive(Debug, Clone)]
pub struct RuntimeFiles {
    dir: PathBuf,
}

/// Holds the single-instance lock for as long as it lives (the OS releases it on exit or crash).
pub struct InstanceLock {
    file: File,
}

impl Drop for InstanceLock {
    fn drop(&mut self) {
        // Closing alone is not enough: a child forked by another thread holds a copy of the
        // descriptor until it execs, and the lock stays with it.
        let _ = FileExt::unlock(&self.file);
    }
}

impl RuntimeFiles {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// `<user local data dir>/runpool`.
    pub fn default_dir() -> Result<PathBuf> {
        dirs::data_local_dir()
            .map(|d| d.join("runpool"))
            .context("cannot determine the user data directory")
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
    pub fn key_path(&self) -> PathBuf {
        self.dir.join("api.key")
    }
    pub fn endpoint_path(&self) -> PathBuf {
        self.dir.join("api.json")
    }
    fn lock_path(&self) -> PathBuf {
        self.dir.join("runpool.lock")
    }

    fn ensure_dir(&self) -> Result<()> {
        std::fs::create_dir_all(&self.dir)
            .with_context(|| format!("cannot create {}", self.dir.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&self.dir, std::fs::Permissions::from_mode(0o700))?;
        }
        Ok(())
    }

    /// `Ok(None)` when another resident process already holds the lock.
    pub fn acquire_lock(&self) -> Result<Option<InstanceLock>> {
        self.ensure_dir()?;
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.lock_path())
            .context("cannot open the lock file")?;
        match file.try_lock_exclusive() {
            Ok(()) => Ok(Some(InstanceLock { file })),
            Err(e) if e.kind() == fs2::lock_contended_error().kind() => Ok(None),
            Err(e) => Err(e).context("cannot lock the lock file"),
        }
    }

    /// Generate a fresh key and write it readable by the current user only.
    pub fn write_key(&self) -> Result<String> {
        self.ensure_dir()?;
        let mut raw = [0u8; 32];
        getrandom::getrandom(&mut raw).map_err(|e| anyhow::anyhow!("no randomness: {e}"))?;
        let key: String = raw.iter().map(|b| format!("{b:02x}")).collect();
        let path = self.key_path();
        // Remove first: an existing file would keep its old (possibly wider) mode.
        let _ = std::fs::remove_file(&path);
        let mut opts = File::options();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        // On Windows the file inherits the ACL of the per-user data directory.
        std::io::Write::write_all(&mut opts.open(&path)?, key.as_bytes())
            .with_context(|| format!("cannot write {}", path.display()))?;
        Ok(key)
    }

    pub fn read_key(&self) -> Result<String> {
        Ok(std::fs::read_to_string(self.key_path())?.trim().to_string())
    }

    pub fn write_endpoint(&self, ep: &Endpoint) -> Result<()> {
        self.ensure_dir()?;
        std::fs::write(self.endpoint_path(), serde_json::to_vec(ep)?)
            .context("cannot write the endpoint file")
    }

    pub fn read_endpoint(&self) -> Result<Endpoint> {
        Ok(serde_json::from_slice(&std::fs::read(
            self.endpoint_path(),
        )?)?)
    }

    /// Called on shutdown so a client does not mistake a stale file for a live process.
    pub fn clear(&self) {
        let _ = std::fs::remove_file(self.endpoint_path());
        let _ = std::fs::remove_file(self.key_path());
    }
}

#[cfg(test)]
pub fn scratch_dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("runpool-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn key_file_is_user_only() {
        use std::os::unix::fs::PermissionsExt;
        let f = RuntimeFiles::new(scratch_dir("key-perms"));
        let key = f.write_key().unwrap();
        assert_eq!(key.len(), 64);
        let mode = std::fs::metadata(f.key_path())
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        assert_eq!(f.read_key().unwrap(), key);
        // Rewriting never leaves a wider mode behind.
        std::fs::set_permissions(f.key_path(), std::fs::Permissions::from_mode(0o644)).unwrap();
        let key2 = f.write_key().unwrap();
        assert_ne!(key, key2);
        let mode = std::fs::metadata(f.key_path())
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn second_instance_cannot_take_the_lock() {
        let f = RuntimeFiles::new(scratch_dir("lock"));
        let first = f.acquire_lock().unwrap();
        assert!(first.is_some());
        assert!(f.acquire_lock().unwrap().is_none());
        drop(first);
        assert!(f.acquire_lock().unwrap().is_some());
    }

    #[test]
    fn endpoint_round_trips_and_clear_removes_it() {
        let f = RuntimeFiles::new(scratch_dir("endpoint"));
        let ep = Endpoint { port: 4242, pid: 7 };
        f.write_endpoint(&ep).unwrap();
        assert_eq!(f.read_endpoint().unwrap(), ep);
        f.write_key().unwrap();
        f.clear();
        assert!(f.read_endpoint().is_err());
        assert!(f.read_key().is_err());
    }
}
