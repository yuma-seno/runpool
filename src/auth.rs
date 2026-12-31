//! Token storage and resolution.
//!
//! Storage sits behind `CredentialStore` (OS keyring, or a 0600 file when no
//! keyring is usable) and lookup behind `TokenProvider`, so another source such as
//! a GitHub App device flow can be added without touching callers.
//! Token values are never printed, logged or returned by any API except
//! `TokenProvider::token`, whose result redacts itself in `Debug`.

use anyhow::{anyhow, Context, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const SERVICE: &str = "runpool";
pub const ENV_VAR: &str = "GITHUB_TOKEN";

/// Store key for a repo token (`runpool/<repo>`) or the default (`runpool/default`).
/// A repo always contains `/`, so it cannot collide with `default`.
pub fn key_for(repo: Option<&str>) -> String {
    format!("{SERVICE}/{}", repo.unwrap_or("default"))
}

pub trait CredentialStore: Send + Sync {
    /// `keyring` or `file`.
    fn kind(&self) -> &'static str;
    fn get(&self, key: &str) -> Result<Option<String>>;
    fn set(&self, key: &str, value: &str) -> Result<()>;
    /// Returns whether an entry existed.
    fn delete(&self, key: &str) -> Result<bool>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Repo,
    Default,
    Env,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Repo => "repo",
            Source::Default => "default",
            Source::Env => "env",
        }
    }
}

pub struct ResolvedToken {
    value: String,
    pub source: Source,
}

impl ResolvedToken {
    pub fn expose(&self) -> &str {
        &self.value
    }
}

impl std::fmt::Debug for ResolvedToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ResolvedToken({:?}, <redacted>)", self.source)
    }
}

pub trait TokenProvider {
    fn token(&self, repo: &str) -> Result<Option<ResolvedToken>>;
}

/// per-repo → default → `GITHUB_TOKEN`.
pub struct StoreProvider<'a> {
    pub store: &'a dyn CredentialStore,
    pub env_token: Option<String>,
}

impl TokenProvider for StoreProvider<'_> {
    fn token(&self, repo: &str) -> Result<Option<ResolvedToken>> {
        let found = |value: String, source| Some(ResolvedToken { value, source });
        if let Some(v) = self.store.get(&key_for(Some(repo)))? {
            return Ok(found(v, Source::Repo));
        }
        if let Some(v) = self.store.get(&key_for(None))? {
            return Ok(found(v, Source::Default));
        }
        Ok(self
            .env_token
            .clone()
            .filter(|t| !t.trim().is_empty())
            .and_then(|t| found(t.trim().to_string(), Source::Env)))
    }
}

pub struct KeyringStore;

impl KeyringStore {
    /// Every keyring call goes through here. The Linux backend (zbus) blocks on a runtime
    /// of its own, which panics on a thread that is already driving one, so the call gets
    /// a thread of its own and callers may be sync or async.
    fn call<T: Send>(
        key: &str,
        op: impl FnOnce(&keyring::Entry) -> keyring::Result<T> + Send,
    ) -> keyring::Result<T> {
        std::thread::scope(|s| {
            s.spawn(|| op(&keyring::Entry::new(SERVICE, key)?))
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
        })
    }
}

impl CredentialStore for KeyringStore {
    fn kind(&self) -> &'static str {
        "keyring"
    }
    fn get(&self, key: &str) -> Result<Option<String>> {
        match Self::call(key, |e| e.get_password()) {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(anyhow!("keyring: {e}")),
        }
    }
    fn set(&self, key: &str, value: &str) -> Result<()> {
        Self::call(key, |e| e.set_password(value)).map_err(|e| anyhow!("keyring: {e}"))
    }
    fn delete(&self, key: &str) -> Result<bool> {
        match Self::call(key, |e| e.delete_credential()) {
            Ok(()) => Ok(true),
            Err(keyring::Error::NoEntry) => Ok(false),
            Err(e) => Err(anyhow!("keyring: {e}")),
        }
    }
}

/// User-only file store, the headless-Linux fallback.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub struct FileStore {
    path: PathBuf,
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
impl FileStore {
    pub fn new(dir: &Path) -> Self {
        Self {
            path: dir.join("tokens.json"),
        }
    }

    fn load(&self) -> Result<BTreeMap<String, String>> {
        match std::fs::read_to_string(&self.path) {
            Ok(s) => serde_json::from_str(&s)
                .with_context(|| format!("{} is not valid", self.path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
            Err(e) => Err(e).with_context(|| format!("reading {}", self.path.display())),
        }
    }

    fn save(&self, map: &BTreeMap<String, String>) -> Result<()> {
        use std::io::Write;
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
        let mut f = opts
            .open(&tmp)
            .with_context(|| format!("writing {}", tmp.display()))?;
        f.write_all(serde_json::to_string(map)?.as_bytes())?;
        f.sync_all()?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

impl CredentialStore for FileStore {
    fn kind(&self) -> &'static str {
        "file"
    }
    fn get(&self, key: &str) -> Result<Option<String>> {
        Ok(self.load()?.get(key).cloned())
    }
    fn set(&self, key: &str, value: &str) -> Result<()> {
        let mut m = self.load()?;
        m.insert(key.to_string(), value.to_string());
        self.save(&m)
    }
    fn delete(&self, key: &str) -> Result<bool> {
        let mut m = self.load()?;
        let existed = m.remove(key).is_some();
        if existed {
            self.save(&m)?;
        }
        Ok(existed)
    }
}

/// Directory for runpool's per-user files (file store, last-check log).
pub fn config_dir() -> Result<PathBuf> {
    dirs::config_dir()
        .map(|d| d.join(SERVICE))
        .ok_or_else(|| anyhow!("cannot determine the user config directory"))
}

/// The OS keyring, or on Linux without a usable Secret Service the file store.
/// The fallback is Linux-only: elsewhere a broken keyring is an error, not a
/// silent downgrade to plaintext.
pub fn select_store(dir: &Path) -> Box<dyn CredentialStore> {
    let keyring = KeyringStore;
    let probe = keyring.get(&key_for(None));
    #[cfg(target_os = "linux")]
    if probe.is_err() {
        return Box::new(FileStore::new(dir));
    }
    let _ = (probe, dir);
    Box::new(keyring)
}

#[cfg(test)]
pub mod testing {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    #[derive(Default)]
    pub struct MemoryStore(pub Mutex<HashMap<String, String>>);

    impl CredentialStore for MemoryStore {
        fn kind(&self) -> &'static str {
            "keyring"
        }
        fn get(&self, key: &str) -> Result<Option<String>> {
            Ok(self.0.lock().unwrap().get(key).cloned())
        }
        fn set(&self, key: &str, value: &str) -> Result<()> {
            self.0.lock().unwrap().insert(key.into(), value.into());
            Ok(())
        }
        fn delete(&self, key: &str) -> Result<bool> {
            Ok(self.0.lock().unwrap().remove(key).is_some())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::MemoryStore;
    use super::*;

    fn provider<'a>(store: &'a MemoryStore, env: Option<&str>) -> StoreProvider<'a> {
        StoreProvider {
            store,
            env_token: env.map(String::from),
        }
    }

    #[test]
    fn resolution_order_repo_default_env() {
        let s = MemoryStore::default();
        let p = provider(&s, Some("envtok"));
        let r = p.token("o/r").unwrap().unwrap();
        assert_eq!((r.expose(), r.source), ("envtok", Source::Env));
        s.set("runpool/default", "deftok").unwrap();
        let r = p.token("o/r").unwrap().unwrap();
        assert_eq!((r.expose(), r.source), ("deftok", Source::Default));
        s.set("runpool/o/r", "repotok").unwrap();
        let r = p.token("o/r").unwrap().unwrap();
        assert_eq!((r.expose(), r.source), ("repotok", Source::Repo));
        let r = p.token("o/other").unwrap().unwrap();
        assert_eq!(r.source, Source::Default);
        assert!(provider(&MemoryStore::default(), None)
            .token("o/r")
            .unwrap()
            .is_none());
    }

    #[test]
    fn debug_redacts_value() {
        let s = MemoryStore::default();
        s.set("runpool/default", "supersecret").unwrap();
        let r = provider(&s, None).token("o/r").unwrap().unwrap();
        assert!(!format!("{r:?}").contains("supersecret"));
    }

    /// The daemon and the CLI commands reach the keyring from async code. Whatever the
    /// keyring answers here (there may be none), asking must not panic. The key is one no
    /// real entry has, so a developer's keyring is not prompted for anything.
    #[tokio::test(flavor = "multi_thread")]
    async fn keyring_can_be_used_from_async_code() {
        let _ = KeyringStore.get("runpool/test/no-such-entry");
        let _ = KeyringStore.delete("runpool/test/no-such-entry");
    }

    #[test]
    fn file_store_roundtrip_and_mode() {
        let d = tempfile::tempdir().unwrap();
        let s = FileStore::new(d.path());
        assert_eq!(s.get("k").unwrap(), None);
        s.set("k", "v").unwrap();
        assert_eq!(s.get("k").unwrap().as_deref(), Some("v"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(d.path().join("tokens.json"))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        assert!(s.delete("k").unwrap());
        assert!(!s.delete("k").unwrap());
    }
}
