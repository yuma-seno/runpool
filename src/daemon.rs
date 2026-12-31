//! The resident process's core: one pool per enabled `[[repo]]`, kept in line with the
//! configuration. Starting a pool goes through [`PoolFactory`], so tests use a fake instead of
//! Docker and GitHub.

use crate::auth::{CredentialStore, StoreProvider, TokenProvider};
use crate::config::{Backoff, Config, RepoConfig};
use crate::logbuf::LogBuffer;
use crate::pool::{self, DRAIN, RUN};
use crate::state::SlotInfo;
use anyhow::{Context, Result};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::{watch, Mutex, Notify};

/// Settings shared by every pool.
#[derive(Clone)]
pub struct Globals {
    pub engine: String,
    pub backoff: Backoff,
    /// Runners of all enabled pools, kept current while the daemon runs.
    pub runners: Arc<AtomicUsize>,
}

/// A started pool: a shutdown level to send it and a way to see when it has finished.
pub struct PoolHandle {
    level: watch::Sender<u8>,
    done: watch::Receiver<bool>,
    slots: Box<dyn Fn() -> Vec<SlotInfo> + Send + Sync>,
    /// What the pool runs: the built tag when the repo has a `dockerfile`, else its `image`.
    image: String,
}

impl PoolHandle {
    /// Run `run(level_rx)` as a task; the pool is finished when it returns.
    pub fn spawn<Fut>(
        run: impl FnOnce(watch::Receiver<u8>) -> Fut,
        slots: impl Fn() -> Vec<SlotInfo> + Send + Sync + 'static,
        image: String,
    ) -> Arc<Self>
    where
        Fut: Future<Output = ()> + Send + 'static,
    {
        let (level, rx) = watch::channel(RUN);
        let (done_tx, done) = watch::channel(false);
        let fut = run(rx);
        tokio::spawn(async move {
            fut.await;
            let _ = done_tx.send(true);
        });
        Arc::new(Self {
            level,
            done,
            slots: Box::new(slots),
            image,
        })
    }

    pub fn image(&self) -> &str {
        &self.image
    }

    pub fn signal(&self, level: u8) {
        self.level.send_if_modified(|l| {
            let up = level > *l;
            if up {
                *l = level;
            }
            up
        });
    }

    pub async fn wait(&self) {
        let _ = self.done.clone().wait_for(|d| *d).await;
    }

    pub fn finished(&self) -> bool {
        *self.done.borrow()
    }

    pub fn slots(&self) -> Vec<SlotInfo> {
        (self.slots)()
    }
}

pub trait PoolFactory: Send + Sync + 'static {
    fn start(
        &self,
        repo: &RepoConfig,
        globals: &Globals,
    ) -> impl Future<Output = Result<Arc<PoolHandle>>> + Send;
}

/// The token for a repo: the credential store first, then the repo's `token_env`.
pub fn resolve_token(store: &dyn CredentialStore, repo: &RepoConfig) -> Result<String> {
    let provider = StoreProvider {
        store,
        env_token: std::env::var(&repo.token_env).ok(),
    };
    Ok(provider
        .token(&repo.display_name())?
        .with_context(|| {
            format!(
                "no token for {}: run `runpool token set` or export {}",
                repo.display_name(),
                repo.token_env
            )
        })?
        .expose()
        .to_string())
}

/// The image a repo's pool runs: the tag `build` returns for its `dockerfile`, else its `image`.
/// A build error is returned as is, so the daemon records it as the pool's failure.
async fn image_for<B, Fut>(repo: &RepoConfig, build: B) -> Result<String>
where
    B: FnOnce(PathBuf, Option<PathBuf>) -> Fut,
    Fut: Future<Output = Result<String>>,
{
    match &repo.dockerfile {
        Some(df) => build(df.clone(), repo.build_context.clone()).await,
        None => Ok(repo.image.clone()),
    }
}

/// Starts real pools: token from the credential store (then the repo's `token_env`), the container engine, the GitHub API.
pub struct RealPoolFactory {
    pub store: Box<dyn CredentialStore>,
    pub state_dir: PathBuf,
}

impl PoolFactory for RealPoolFactory {
    async fn start(&self, repo: &RepoConfig, globals: &Globals) -> Result<Arc<PoolHandle>> {
        let token = resolve_token(self.store.as_ref(), repo)?;
        let gh = crate::github::GitHub::new(&repo.api_url, repo.scope()?, token)?;
        let engine = crate::engine::Engine::detect(&globals.engine).await?;
        crate::isolation::check_engine(repo, &engine)?;
        let eng = &engine;
        let image = image_for(repo, |df, ctx| async move {
            eng.build(&df, ctx.as_deref()).await
        })
        .await?;
        std::fs::create_dir_all(&self.state_dir)?;
        let state_path = self.state_dir.join(format!(
            "{}.state.json",
            pool::sanitize(&repo.display_name())
        ));
        let state = crate::state::State::new(state_path, repo.size, engine.bin(), &image);
        let pool = Arc::new(pool::Pool {
            host: pool::host_name(),
            cfg: repo.clone(),
            backoff: globals.backoff.clone(),
            gh,
            engine,
            image,
            state: std::sync::Arc::new(state),
            cache_dir: match crate::cache::enabled(repo) {
                Some((c, _)) => crate::cache::data_dir(c, &self.state_dir, &repo.display_name()),
                None => Default::default(),
            },
            cache_up: Default::default(),
            runners: globals.runners.clone(),
            watch: Default::default(),
        });
        let for_slots = pool.clone();
        let image = pool.image.clone();
        Ok(PoolHandle::spawn(
            move |rx| async move {
                if let Err(e) = pool.run(rx).await {
                    tracing::error!(error = %e, "pool failed");
                }
            },
            move || for_slots.state.slots(),
            image,
        ))
    }
}

#[derive(Debug)]
pub enum DaemonError {
    NotFound(String),
    Conflict(String),
    Invalid(String),
    Internal(String),
}

struct Entry {
    handle: Arc<PoolHandle>,
    /// The configuration the pool was started with; a different one means a restart.
    spec: RepoConfig,
}

struct Inner {
    config: Config,
    pools: HashMap<String, Entry>,
    /// Pools told to stop that are still finishing their busy runners.
    draining: HashMap<String, Arc<PoolHandle>>,
    /// Why an enabled repo has no pool.
    failed: HashMap<String, String>,
    /// Repos whose pool is being started right now (the lock is not held meanwhile).
    starting: HashSet<String>,
    /// "Pause all": every pool is drained, the configuration is left as it is.
    paused: bool,
}

#[derive(Debug, Serialize)]
pub struct RepoStatus {
    pub id: String,
    pub kind: &'static str,
    pub enabled: bool,
    pub size: usize,
    pub image: String,
    pub labels: Vec<String>,
    pub isolation: crate::config::Isolation,
    pub nested_containers: bool,
    /// running | draining | disabled | failed | stopped
    pub state: &'static str,
    pub error: Option<String>,
    pub slots: Vec<SlotInfo>,
}

#[derive(Debug, Serialize)]
pub struct ChangeResult {
    pub id: String,
    pub changed: bool,
    /// False when the change is only saved (take effect on reload/restart, or with `now`).
    pub applied: bool,
    pub warnings: Vec<String>,
}

pub struct Daemon<F: PoolFactory> {
    factory: F,
    config_path: PathBuf,
    inner: Mutex<Inner>,
    started: Instant,
    shutting_down: AtomicBool,
    /// Shared with every pool (see [`Globals::runners`]).
    runners: Arc<AtomicUsize>,
    /// Set by the API: the same requests as the first and second Ctrl+C. `notify_one` keeps a
    /// permit, so a request that arrives before the resident loop waits is not lost.
    drain_requested: Notify,
    force_requested: Notify,
    pub logs: Arc<LogBuffer>,
}

fn find<'a>(cfg: &'a Config, id: &str) -> Option<&'a RepoConfig> {
    cfg.repos.iter().find(|r| r.display_name() == id)
}

impl<F: PoolFactory> Daemon<F> {
    pub fn new(
        factory: F,
        config_path: PathBuf,
        config: Config,
        logs: Arc<LogBuffer>,
    ) -> Arc<Self> {
        let runners = Arc::new(AtomicUsize::new(config.runner_count()));
        Arc::new(Self {
            runners,
            factory,
            config_path,
            inner: Mutex::new(Inner {
                config,
                pools: HashMap::new(),
                draining: HashMap::new(),
                failed: HashMap::new(),
                starting: HashSet::new(),
                paused: false,
            }),
            started: Instant::now(),
            shutting_down: AtomicBool::new(false),
            drain_requested: Notify::new(),
            force_requested: Notify::new(),
            logs,
        })
    }

    pub fn uptime_secs(&self) -> u64 {
        self.started.elapsed().as_secs()
    }

    /// Start a pool for every enabled repo; failures are recorded per repo, not fatal.
    pub async fn start_enabled(self: &Arc<Self>) {
        let ids: Vec<String> = {
            let g = self.inner.lock().await;
            g.config.repos.iter().map(|r| r.display_name()).collect()
        };
        for id in ids {
            self.reconcile(&id).await;
        }
    }

    fn persist(&self, cfg: &Config) -> Result<(), DaemonError> {
        cfg.save(&self.config_path)
            .map_err(|e| DaemonError::Internal(format!("{e:#}")))
    }

    /// Drain what no longer matches the configuration. Returns the spec to start when `id`
    /// needs a new pool, and marks it as starting so nobody else starts it too.
    fn settle(self: &Arc<Self>, g: &mut Inner, id: &str) -> Option<(RepoConfig, Globals)> {
        // Every change of the configuration comes through here.
        self.runners
            .store(g.config.runner_count(), Ordering::Relaxed);
        if self.shutting_down.load(Ordering::SeqCst) {
            return None;
        }
        let want = find(&g.config, id)
            .filter(|r| r.enabled && !g.paused)
            .cloned();
        match (want, g.pools.get(id)) {
            (Some(w), Some(e)) if e.spec != w => self.drain(g, id),
            (None, Some(_)) => self.drain(g, id),
            (Some(w), None) if !g.draining.contains_key(id) && !g.starting.contains(id) => {
                g.starting.insert(id.to_string());
                let globals = Globals {
                    engine: g.config.engine.clone(),
                    backoff: g.config.backoff.clone(),
                    runners: self.runners.clone(),
                };
                return Some((w, globals));
            }
            (None, None) => {
                g.failed.remove(id);
            }
            _ => {}
        }
        None
    }

    /// Make the running pool for `id` match the configuration: start it, restart it when its
    /// settings changed, or drain it when the repo is disabled or gone. A pool that is still
    /// draining is reconciled again once it has finished.
    ///
    /// The lock is not held while a pool starts (a start can build an image); a change made
    /// meanwhile is picked up when the start finishes.
    async fn reconcile(self: &Arc<Self>, id: &str) -> Option<String> {
        loop {
            let (w, globals) = {
                let mut g = self.inner.lock().await;
                self.settle(&mut g, id)?
            };
            let started = self.factory.start(&w, &globals).await;
            let mut g = self.inner.lock().await;
            g.starting.remove(id);
            match started {
                Ok(handle) => {
                    g.failed.remove(id);
                    if self.shutting_down.load(Ordering::SeqCst) {
                        handle.signal(DRAIN);
                    }
                    g.pools.insert(id.to_string(), Entry { handle, spec: w });
                    // The configuration may have changed while the pool was starting.
                    self.settle(&mut g, id);
                    return None;
                }
                Err(e) => {
                    let msg = format!("{e:#}");
                    tracing::warn!(repo = id, error = %msg, "pool did not start");
                    g.failed.insert(id.to_string(), msg.clone());
                    if find(&g.config, id).filter(|r| r.enabled) == Some(&w) {
                        return Some(format!("{id}: pool did not start: {msg}"));
                    }
                }
            }
        }
    }

    fn drain(self: &Arc<Self>, g: &mut Inner, id: &str) {
        let Some(entry) = g.pools.remove(id) else {
            return;
        };
        let handle = entry.handle;
        handle.signal(DRAIN);
        g.draining.insert(id.to_string(), handle.clone());
        let me = self.clone();
        let id = id.to_string();
        tokio::spawn(async move {
            handle.wait().await;
            me.inner.lock().await.draining.remove(&id);
            me.reconcile(&id).await;
        });
    }

    pub async fn repos(&self) -> Vec<RepoStatus> {
        let g = self.inner.lock().await;
        let mut out: Vec<RepoStatus> = g.config.repos.iter().map(|r| status_of(&g, r)).collect();
        // Removed repos whose busy runners are still finishing.
        for (id, h) in &g.draining {
            if find(&g.config, id).is_none() {
                out.push(RepoStatus {
                    id: id.clone(),
                    kind: if id.contains('/') { "repo" } else { "org" },
                    enabled: false,
                    size: 0,
                    image: String::new(),
                    labels: vec![],
                    isolation: Default::default(),
                    nested_containers: false,
                    state: "draining",
                    error: None,
                    slots: h.slots(),
                });
            }
        }
        out
    }

    /// Whether `id`'s cache server is running; `None` when it has none configured.
    pub async fn cache_up(&self, id: &str) -> Option<bool> {
        let (engine, enabled) = {
            let g = self.inner.lock().await;
            let r = find(&g.config, id)?;
            (g.config.engine.clone(), crate::cache::enabled(r).is_some())
        };
        if !enabled {
            return None;
        }
        Some(match crate::engine::Engine::detect(&engine).await {
            Ok(e) => crate::cache::running(e.bin(), id).await,
            Err(_) => false,
        })
    }

    pub async fn repo(&self, id: &str) -> Result<(RepoStatus, RepoConfig), DaemonError> {
        let g = self.inner.lock().await;
        let r = find(&g.config, id).ok_or_else(|| DaemonError::NotFound(id.into()))?;
        Ok((status_of(&g, r), r.clone()))
    }

    pub async fn add(self: &Arc<Self>, repo: RepoConfig) -> Result<ChangeResult, DaemonError> {
        let id = repo.display_name();
        let mut g = self.inner.lock().await;
        if find(&g.config, &id).is_some() {
            return Err(DaemonError::Conflict(format!("{id} is already configured")));
        }
        if g.draining.contains_key(&id) {
            return Err(DaemonError::Conflict(format!(
                "{id} is still draining; add it again when its runners have finished"
            )));
        }
        let mut next = g.config.clone();
        next.repos.push(repo);
        next.validate()
            .map_err(|e| DaemonError::Invalid(format!("{e:#}")))?;
        self.persist(&next)?;
        g.config = next;
        drop(g);
        let warnings = self.reconcile(&id).await.into_iter().collect();
        Ok(ChangeResult {
            id,
            changed: true,
            applied: true,
            warnings,
        })
    }

    pub async fn remove(self: &Arc<Self>, id: &str) -> Result<ChangeResult, DaemonError> {
        let mut g = self.inner.lock().await;
        let mut next = g.config.clone();
        let before = next.repos.len();
        next.repos.retain(|r| r.display_name() != id);
        if next.repos.len() == before {
            return Err(DaemonError::NotFound(id.into()));
        }
        self.persist(&next)?;
        g.config = next;
        drop(g);
        self.reconcile(id).await;
        Ok(ChangeResult {
            id: id.into(),
            changed: true,
            applied: true,
            warnings: vec![],
        })
    }

    /// Replace the settings of a configured repo; its pool restarts if they affect it.
    pub async fn update(
        self: &Arc<Self>,
        id: &str,
        repo: RepoConfig,
    ) -> Result<ChangeResult, DaemonError> {
        if repo.display_name() != id {
            return Err(DaemonError::Invalid(
                "the repo/org of an entry cannot change; remove it and add the new one".into(),
            ));
        }
        let mut g = self.inner.lock().await;
        let idx = g
            .config
            .repos
            .iter()
            .position(|r| r.display_name() == id)
            .ok_or_else(|| DaemonError::NotFound(id.into()))?;
        if g.config.repos[idx] == repo {
            return Ok(ChangeResult {
                id: id.into(),
                changed: false,
                applied: true,
                warnings: vec![],
            });
        }
        let mut next = g.config.clone();
        next.repos[idx] = repo;
        next.validate()
            .map_err(|e| DaemonError::Invalid(format!("{e:#}")))?;
        self.persist(&next)?;
        g.config = next;
        drop(g);
        let warnings = self.reconcile(id).await.into_iter().collect();
        Ok(ChangeResult {
            id: id.into(),
            changed: true,
            applied: true,
            warnings,
        })
    }

    /// Flip `enabled`. Without `now` the change is only saved; with it the pool is started
    /// or drained immediately.
    pub async fn set_enabled(
        self: &Arc<Self>,
        id: &str,
        enabled: bool,
        now: bool,
    ) -> Result<ChangeResult, DaemonError> {
        let mut g = self.inner.lock().await;
        let idx = g
            .config
            .repos
            .iter()
            .position(|r| r.display_name() == id)
            .ok_or_else(|| DaemonError::NotFound(id.into()))?;
        let changed = g.config.repos[idx].enabled != enabled;
        if changed {
            let mut next = g.config.clone();
            next.repos[idx].enabled = enabled;
            self.persist(&next)?;
            g.config = next;
        }
        drop(g);
        let mut warnings = vec![];
        if now {
            warnings.extend(self.reconcile(id).await);
        }
        Ok(ChangeResult {
            id: id.into(),
            changed,
            applied: now || !changed,
            warnings,
        })
    }

    // Used by the tray (feature `gui`); the CLI/API do not need them.
    #[cfg_attr(not(feature = "gui"), allow(dead_code))]
    pub fn is_shutting_down(&self) -> bool {
        self.shutting_down.load(Ordering::SeqCst)
    }

    #[cfg_attr(not(feature = "gui"), allow(dead_code))]
    pub async fn is_paused(&self) -> bool {
        self.inner.lock().await.paused
    }

    /// Drain every pool (`true`) or start the enabled repos again (`false`) without touching
    /// the configuration file.
    #[cfg_attr(not(feature = "gui"), allow(dead_code))]
    pub async fn set_paused(self: &Arc<Self>, paused: bool) {
        let ids: Vec<String> = {
            let mut g = self.inner.lock().await;
            g.paused = paused;
            let mut ids: Vec<String> = g.config.repos.iter().map(|r| r.display_name()).collect();
            ids.extend(g.pools.keys().cloned());
            ids.sort();
            ids.dedup();
            ids
        };
        for id in ids {
            self.reconcile(&id).await;
        }
    }

    /// Re-read the configuration file and apply the difference to the running pools.
    pub async fn reload(self: &Arc<Self>) -> Result<Vec<String>, DaemonError> {
        let cfg =
            Config::load(&self.config_path).map_err(|e| DaemonError::Invalid(format!("{e:#}")))?;
        let mut ids: Vec<String> = {
            let mut g = self.inner.lock().await;
            g.config = cfg;
            let mut ids: Vec<String> = g.config.repos.iter().map(|r| r.display_name()).collect();
            ids.extend(g.pools.keys().cloned());
            ids
        };
        ids.sort();
        ids.dedup();
        let mut warnings = vec![];
        for id in ids {
            warnings.extend(self.reconcile(&id).await);
        }
        Ok(warnings)
    }

    /// Raise every pool (running or draining) to `level`.
    pub async fn signal_all(&self, level: u8) {
        let g = self.inner.lock().await;
        for h in g
            .pools
            .values()
            .map(|e| &e.handle)
            .chain(g.draining.values())
        {
            h.signal(level);
        }
    }

    /// Ask the resident loop to drain (`force`: to stop the busy runners too).
    pub fn request_shutdown(&self, force: bool) {
        self.drain_requested.notify_one();
        if force {
            self.force_requested.notify_one();
        }
    }

    pub async fn drain_requested(&self) {
        self.drain_requested.notified().await
    }

    pub async fn force_requested(&self) {
        self.force_requested.notified().await
    }

    /// Drain every pool and wait until all of them have finished.
    pub async fn shutdown(&self) {
        self.shutting_down.store(true, Ordering::SeqCst);
        self.signal_all(DRAIN).await;
        // A pool that is still starting drains itself once it exists; wait for it to appear.
        while !self.inner.lock().await.starting.is_empty() {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        let handles: Vec<Arc<PoolHandle>> = {
            let g = self.inner.lock().await;
            g.pools
                .values()
                .map(|e| e.handle.clone())
                .chain(g.draining.values().cloned())
                .collect()
        };
        for h in handles {
            h.wait().await;
        }
    }
}

fn status_of(g: &Inner, r: &RepoConfig) -> RepoStatus {
    let id = r.display_name();
    let pool = g.pools.get(&id);
    let draining = g.draining.get(&id);
    let (state, error) = match (pool, draining, g.failed.get(&id)) {
        (Some(e), _, _) if !e.handle.finished() => ("running", None),
        (_, Some(_), _) => ("draining", None),
        (_, _, Some(err)) => ("failed", Some(err.clone())),
        _ if !r.enabled => ("disabled", None),
        _ => ("stopped", None),
    };
    RepoStatus {
        kind: if r.org.is_some() { "org" } else { "repo" },
        enabled: r.enabled,
        size: r.size,
        // A running pool reports what it actually runs (the built tag); otherwise the configured image.
        image: pool
            .map(|e| e.handle.image())
            .or_else(|| draining.map(|h| h.image()))
            .unwrap_or(&r.image)
            .to_string(),
        labels: r.labels.clone(),
        isolation: r.isolation,
        nested_containers: r.nested_containers,
        state,
        error,
        slots: pool
            .map(|e| e.handle.slots())
            .or_else(|| draining.map(|h| h.slots()))
            .unwrap_or_default(),
        id,
    }
}

#[cfg(test)]
mod tests {
    use super::testing::FakeFactory;
    use super::*;

    #[tokio::test]
    async fn pause_drains_every_pool_and_resume_starts_them_again() {
        let fake = Arc::new(FakeFactory::default());
        let config = Config::parse("[[repo]]\nrepo = \"a/b\"\n").unwrap();
        let daemon = Daemon::new(
            fake.clone(),
            std::env::temp_dir().join("runpool-pause-test.toml"),
            config,
            LogBuffer::new(),
        );
        daemon.start_enabled().await;
        assert_eq!(fake.started.lock().unwrap().len(), 1);

        daemon.set_paused(true).await;
        assert!(daemon.is_paused().await);
        while daemon.repos().await[0].state == "draining"
            || daemon.repos().await[0].state == "running"
        {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert_eq!(*fake.stopped.lock().unwrap(), vec!["a/b".to_string()]);

        daemon.set_paused(false).await;
        assert!(!daemon.is_paused().await);
        assert_eq!(fake.started.lock().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn pools_are_told_how_many_runners_share_the_machine() {
        let fake = Arc::new(FakeFactory::default());
        let config = Config::parse(
            "[[repo]]\nrepo = \"a/b\"\nsize = 2\n[[repo]]\nrepo = \"c/d\"\nsize = 3\n",
        )
        .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let daemon = Daemon::new(
            fake.clone(),
            dir.path().join("config.toml"),
            config,
            LogBuffer::new(),
        );
        daemon.start_enabled().await;
        let runners = fake.runners.lock().unwrap().clone();
        assert_eq!(runners.load(Ordering::Relaxed), 5);

        // A pool that keeps running sees the change too.
        daemon.set_enabled("c/d", false, true).await.unwrap();
        assert_eq!(runners.load(Ordering::Relaxed), 2);
    }

    fn repo_with(extra: &str) -> RepoConfig {
        let c = Config::parse(&format!(
            "[[repo]]\nrepo = \"a/b\"\nimage = \"plain\"\n{extra}"
        ))
        .unwrap();
        c.repos[0].clone()
    }

    #[tokio::test]
    async fn a_dockerfile_replaces_the_image_with_the_built_tag() {
        let repo = repo_with("dockerfile = \"d/Dockerfile\"\nbuild_context = \"ctx\"\n");
        let image = image_for(&repo, |df, ctx| {
            let got = format!("built:{}:{}", df.display(), ctx.unwrap().display());
            async move { Ok(got) }
        })
        .await
        .unwrap();
        assert_eq!(image, "built:d/Dockerfile:ctx");

        let plain = image_for(&repo_with(""), |_, _| async {
            panic!("no dockerfile, nothing to build")
        })
        .await
        .unwrap();
        assert_eq!(plain, "plain");
    }

    #[tokio::test]
    async fn status_shows_the_built_tag_of_a_running_pool() {
        let config = Config::parse(
            "[[repo]]\nrepo = \"a/b\"\nimage = \"base\"\ndockerfile = \"d/Dockerfile\"\n\
             [[repo]]\nrepo = \"c/d\"\nimage = \"plain\"\n",
        )
        .unwrap();
        let daemon = Daemon::new(
            Arc::new(FakeFactory::default()),
            std::env::temp_dir().join("runpool-status-image-test.toml"),
            config,
            LogBuffer::new(),
        );
        daemon.start_enabled().await;
        let repos = daemon.repos().await;
        assert_eq!(repos[0].image, "built:d/Dockerfile");
        assert_eq!(repos[1].image, "plain");
    }

    #[tokio::test]
    async fn a_build_error_marks_the_pool_failed_with_the_message() {
        struct Building;
        impl PoolFactory for Building {
            async fn start(&self, repo: &RepoConfig, _: &Globals) -> Result<Arc<PoolHandle>> {
                image_for(repo, |_, _| async {
                    anyhow::bail!("docker build failed: step 3")
                })
                .await?;
                unreachable!("the build fails")
            }
        }
        let config =
            Config::parse("[[repo]]\nrepo = \"a/b\"\ndockerfile = \"Dockerfile\"\n").unwrap();
        let daemon = Daemon::new(
            Building,
            std::env::temp_dir().join("runpool-build-fail-test.toml"),
            config,
            LogBuffer::new(),
        );
        daemon.start_enabled().await;
        let repos = daemon.repos().await;
        assert_eq!(repos[0].state, "failed");
        assert!(repos[0]
            .error
            .as_deref()
            .unwrap()
            .contains("docker build failed: step 3"));
    }
}

#[cfg(test)]
pub mod testing {
    use super::*;
    use std::sync::Mutex as StdMutex;

    /// Records which repos were started and which pools were told to stop.
    #[derive(Default)]
    pub struct FakeFactory {
        pub started: StdMutex<Vec<RepoConfig>>,
        pub stopped: Arc<StdMutex<Vec<String>>>,
        pub fail_for: StdMutex<Option<String>>,
        /// The runner count the last started pool was handed.
        pub runners: StdMutex<Arc<AtomicUsize>>,
        /// How long `start` takes, to stand in for an image build.
        pub start_delay: StdMutex<std::time::Duration>,
    }

    impl PoolFactory for Arc<FakeFactory> {
        async fn start(&self, repo: &RepoConfig, g: &Globals) -> Result<Arc<PoolHandle>> {
            *self.runners.lock().unwrap() = g.runners.clone();
            let delay = *self.start_delay.lock().unwrap();
            tokio::time::sleep(delay).await;
            if self.fail_for.lock().unwrap().as_deref() == Some(&repo.display_name()) {
                anyhow::bail!("no token");
            }
            self.started.lock().unwrap().push(repo.clone());
            let stopped = self.stopped.clone();
            let name = repo.display_name();
            let size = repo.size;
            let image = match &repo.dockerfile {
                Some(df) => format!("built:{}", df.display()),
                None => repo.image.clone(),
            };
            Ok(PoolHandle::spawn(
                move |mut rx| async move {
                    let _ = rx.wait_for(|l| *l >= DRAIN).await;
                    stopped.lock().unwrap().push(name);
                },
                move || {
                    (0..size)
                        .map(|slot| SlotInfo {
                            slot,
                            phase: "idle".into(),
                            runner_name: None,
                            runner_id: None,
                            since: 0,
                            consecutive_failures: 0,
                            completed_jobs: 0,
                            last_error: None,
                            results_url_replaced: None,
                        })
                        .collect()
                },
                image,
            ))
        }
    }
}
