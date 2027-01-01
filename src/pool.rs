//! The pool: N slots, each looping "register JIT runner -> run container -> discard".

use crate::config::{Backoff, RepoConfig};
use crate::engine::Engine;
use crate::github::{retry_after_of, GitHub};
use crate::limits::{Exceeded, Limits};
use crate::state::State;
use crate::wall::Wall;
use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::sync::watch;
use tokio::task::JoinSet;

/// Shutdown level carried on the watch channel.
pub const RUN: u8 = 0;
/// Stop starting new runners; let busy ones finish, stop idle ones.
pub const DRAIN: u8 = 1;
/// Stop everything now.
pub const FORCE: u8 = 2;

pub struct Pool {
    pub cfg: RepoConfig,
    pub backoff: Backoff,
    pub gh: GitHub,
    pub engine: Engine,
    pub image: String,
    pub state: Arc<State>,
    pub host: String,
    /// Host folder of this pool's cache server (used only when one is configured).
    pub cache_dir: std::path::PathBuf,
    /// Set by `run` once the cache server started. Runners join the cache network only then:
    /// with no network, `--network` would make every runner fail to start.
    pub cache_up: AtomicBool,
    /// Runners of all pools on this machine, which share it (see [`crate::limits`]).
    pub runners: Arc<AtomicUsize>,
    pub watch: Watch,
}

/// How a running `strict` runner is watched.
pub struct Watch {
    /// How often its job and its disk use are looked at.
    pub every: Duration,
    /// The length of a configured minute; tests shorten it.
    pub minute: Duration,
}

impl Default for Watch {
    fn default() -> Self {
        Self {
            every: Duration::from_secs(60),
            minute: Duration::from_secs(60),
        }
    }
}

/// What a `strict` runner is started inside.
struct Strict {
    wall: Wall,
    limits: Limits,
}

enum Outcome {
    Job,
    Stopped,
    Failed(String),
}

pub fn sanitize(s: &str) -> String {
    let t: String = s
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let t = t.trim_matches('-').to_string();
    if t.is_empty() {
        "host".into()
    } else {
        t
    }
}

pub fn host_name() -> String {
    let h = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .or_else(|_| std::env::var("HOST"))
        .unwrap_or_else(|_| "host".into());
    sanitize(&h)
}

/// A name for `pool` in engine object names and folders that no other pool shares: `sanitize`
/// alone reads `a-b/c` and `a/b-c` the same. Short enough that a prefixed container name is
/// still a DNS label.
pub fn slug(pool: &str) -> String {
    let hash = Sha256::digest(pool);
    let mut readable = sanitize(pool);
    readable.truncate(40);
    format!(
        "{readable}-{:02x}{:02x}{:02x}{:02x}",
        hash[0], hash[1], hash[2], hash[3]
    )
}

fn rand_suffix() -> String {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0) as u64;
    let mix = n
        .wrapping_mul(6364136223846793005)
        .wrapping_add((std::process::id() as u64).wrapping_mul(1442695040888963407));
    format!("{:06x}", (mix >> 20) & 0xff_ffff)
}

/// Exponential backoff: `min * 2^(fails-1)` capped at `max`, plus `jitter` (0.0..=1.0) * 25%.
pub fn backoff_delay(fails: u32, min: u64, max: u64, jitter: f64) -> Duration {
    let exp = fails.saturating_sub(1).min(20);
    let base = min.saturating_mul(1u64 << exp).min(max) as f64;
    Duration::from_secs_f64(base * (1.0 + 0.25 * jitter.clamp(0.0, 1.0)))
}

fn jitter() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| (d.subsec_nanos() % 1000) as f64 / 1000.0)
        .unwrap_or(0.0)
}

async fn wait_level(rx: &mut watch::Receiver<u8>, level: u8) {
    let _ = rx.wait_for(|v| *v >= level).await;
}

/// The cache settings a runner joins, if any. Only a running server counts: with the network
/// missing, `--network` would stop the runner from starting at all, so it runs without a cache.
fn runner_cache(cfg: &RepoConfig, cache_up: bool) -> Option<&crate::config::CacheConfig> {
    crate::cache::enabled(cfg)
        .map(|(c, _)| c)
        .filter(|_| cache_up)
}

/// Forward a runner container's output to the log. With `state`, the start script's report of
/// how many cache addresses it redirected is recorded on the slot.
fn pipe_logs<R: AsyncRead + Unpin + Send + 'static>(r: R, slot: usize, state: Option<Arc<State>>) {
    tokio::spawn(async move {
        let mut lines = BufReader::new(r).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if let (Some(n), Some(state)) = (crate::cache::parse_report(&line), &state) {
                state.update(slot, |s| s.results_url_replaced = Some(n));
            }
            tracing::info!(target: "runner", slot, "{line}");
        }
    });
}

/// How often idle offline registrations of this pool are deleted while it runs.
const REAP_INTERVAL: Duration = Duration::from_secs(300);

impl Pool {
    pub fn runner_prefix(&self) -> String {
        format!("{}-{}-", sanitize(&self.cfg.name_prefix), self.host)
    }

    /// `run` arguments, command and job-started hook of a runner: with a running cache server it
    /// starts through the script that points it at the server, and a `custom` one joins the
    /// server's network (a `strict` one gets its network from its [`Wall`]).
    fn runner_args(&self) -> (Vec<String>, Option<Vec<String>>, Option<String>) {
        let mut args = run_extra_args(&self.image, &self.cfg.extra_args);
        if self.cfg.nested_containers {
            // SELinux separation off and the device for the inner image storage.
            args.extend(
                ["--security-opt", "label=disable", "--device", "/dev/fuse"].map(String::from),
            );
        }
        let strict = self.cfg.is_strict();
        if strict {
            args.extend([
                "-e".to_string(),
                format!("ACTIONS_RUNNER_HOOK_JOB_STARTED={}", crate::hook::PATH),
            ]);
        }
        let cache = runner_cache(&self.cfg, self.cache_up.load(Ordering::Relaxed));
        // Without the guard the hook only warns about the cache, and the start script points the
        // runner at it when there is something to warn about.
        let hook = (strict || cache.is_some())
            .then(|| crate::hook::script(strict, crate::cache::UNREDIRECTED_MARKER));
        let Some(cache) = cache else {
            return (args, self.cfg.command.clone(), hook);
        };
        let has_network = args
            .iter()
            .any(|a| a == "--network" || a.starts_with("--network="));
        if !self.cfg.is_strict() && !has_network {
            let network = crate::wall::network_name(&self.cfg.display_name());
            args.extend(["--network".to_string(), network]);
        }
        let (args, cmd) = crate::cache::route_runner(
            cache,
            &self.cfg.display_name(),
            args,
            self.cfg.command.as_deref(),
        );
        (args, Some(cmd), hook)
    }

    /// Start the container of one registered runner; its output is the child's.
    async fn spawn(
        &self,
        name: &str,
        jit: &str,
        strict: Option<&Strict>,
    ) -> Result<tokio::process::Child> {
        let (mut run_args, command, hook) = self.runner_args();
        if let Some(s) = strict {
            run_args.extend(s.wall.runner_args());
            run_args.extend(s.limits.args());
        }
        self.engine
            .spawn_runner(
                name,
                &self.cfg.display_name(),
                &self.image,
                &self.cfg.jit_env,
                jit,
                &run_args,
                command.as_deref(),
                hook.as_deref(),
            )
            .await
    }

    fn runner_name(&self, slot: usize) -> String {
        format!("{}{}-{}", self.runner_prefix(), slot, rand_suffix())
    }

    /// Remove containers and runners left by a previous crashed run (same host + prefix).
    /// Containers are matched by pool label too, so another pool's are never touched.
    pub async fn cleanup_orphans(&self) {
        self.engine
            .remove_by_prefix(&self.runner_prefix(), &self.cfg.display_name())
            .await;
        self.reap_offline_runners().await;
    }

    /// Delete idle `offline` registrations with this pool's prefix: the leftovers of a killed
    /// process stay registered for a while. Names of the current slots are spared, since a
    /// runner is `offline` between registering and its container connecting.
    pub async fn reap_offline_runners(&self) {
        let prefix = self.runner_prefix();
        match self.gh.list_runners().await {
            Ok(list) => {
                // Snapshot after the list: a slot that registered after the list cannot be in it,
                // and one that registered before it already has its name set.
                let mine: Vec<String> = self
                    .state
                    .slots()
                    .into_iter()
                    .filter_map(|s| s.runner_name)
                    .collect();
                for r in list.iter().filter(|r| {
                    r.name.starts_with(&prefix)
                        && !r.busy
                        && r.status == "offline"
                        && !mine.contains(&r.name)
                }) {
                    tracing::info!(runner = %r.name, "deleting orphaned runner registration");
                    if let Err(e) = self.gh.delete_runner(r.id).await {
                        tracing::warn!(runner = %r.name, error = %e, "could not delete orphan");
                    }
                }
            }
            Err(e) => tracing::warn!(error = %e, "could not list runners for orphan cleanup"),
        }
    }

    pub async fn run(self: Arc<Self>, rx: watch::Receiver<u8>) -> Result<()> {
        self.cleanup_orphans().await;
        // A cache that does not start costs speed, not correctness: runners go on without it and
        // `runpool doctor` reports it as down.
        if let Some((c, image)) = crate::cache::enabled(&self.cfg) {
            let dir = &self.cache_dir;
            match self
                .engine
                .start_cache(c, image, &self.cfg.display_name(), dir)
                .await
            {
                Ok(()) => self.cache_up.store(true, Ordering::Relaxed),
                Err(e) => tracing::error!(error = %e, "cache server did not start"),
            }
        }
        tracing::info!(size = self.cfg.size, engine = self.engine.bin(), image = %self.image, "pool starting");

        let mut set = JoinSet::new();
        for slot in 0..self.cfg.size {
            let me = self.clone();
            let rx = rx.clone();
            set.spawn(async move { me.slot_loop(slot, rx).await });
        }
        let hb = {
            let me = self.clone();
            let mut rx = rx.clone();
            tokio::spawn(async move {
                loop {
                    tokio::select! {
                        _ = tokio::time::sleep(Duration::from_secs(5)) => me.state.flush(),
                        _ = wait_level(&mut rx, FORCE + 1) => break,
                    }
                }
            })
        };
        let reaper = {
            let me = self.clone();
            tokio::spawn(async move {
                let mut tick = tokio::time::interval(REAP_INTERVAL);
                tick.tick().await; // startup already reaped
                loop {
                    tick.tick().await;
                    me.reap_offline_runners().await;
                }
            })
        };
        while let Some(r) = set.join_next().await {
            if let Err(e) = r {
                tracing::error!(error = %e, "slot task crashed");
            }
        }
        hb.abort();
        reaper.abort();
        if crate::cache::enabled(&self.cfg).is_some() {
            self.engine.stop_cache(&self.cfg.display_name()).await;
        }
        self.state.flush();
        tracing::info!("pool stopped");
        Ok(())
    }

    async fn slot_loop(&self, slot: usize, mut rx: watch::Receiver<u8>) {
        // Stagger startup a little to avoid an API burst.
        let stagger = Duration::from_millis(400 * slot as u64);
        tokio::select! { _ = tokio::time::sleep(stagger) => {}, _ = wait_level(&mut rx, DRAIN) => {} }
        let mut fails: u32 = 0;
        while *rx.borrow() == RUN {
            let outcome = self.run_once(slot, &mut rx).await;
            let (err, retry_after) = match outcome {
                Ok(Outcome::Job) => {
                    fails = 0;
                    self.state.update(slot, |s| {
                        s.completed_jobs += 1;
                        s.consecutive_failures = 0;
                        s.last_error = None;
                    });
                    continue;
                }
                Ok(Outcome::Stopped) => continue,
                Ok(Outcome::Failed(m)) => (m, None),
                Err(e) => (format!("{e:#}"), retry_after_of(&e)),
            };
            fails += 1;
            let mut delay = backoff_delay(
                fails,
                self.backoff.min_secs,
                self.backoff.max_secs,
                jitter(),
            );
            if let Some(ra) = retry_after {
                delay = delay.max(ra);
            }
            tracing::warn!(slot, fails, retry_in = ?delay, error = %err, "slot failed");
            self.state.update(slot, |s| {
                s.phase = "backoff".into();
                s.runner_name = None;
                s.runner_id = None;
                s.consecutive_failures = fails;
                s.last_error = Some(err);
            });
            tokio::select! { _ = tokio::time::sleep(delay) => {}, _ = wait_level(&mut rx, DRAIN) => {} }
        }
        self.state.update(slot, |s| {
            s.phase = "stopped".into();
            s.runner_name = None;
            s.runner_id = None;
        });
    }

    async fn run_once(&self, slot: usize, rx: &mut watch::Receiver<u8>) -> Result<Outcome> {
        let name = self.runner_name(slot);
        self.state.update(slot, |s| {
            s.phase = "registering".into();
            s.runner_name = Some(name.clone());
            s.runner_id = None;
            s.results_url_replaced = None;
        });

        // Before anything is registered: without its rules and limits there is no runner.
        let strict = if self.cfg.is_strict() {
            Some(self.enclose(&name).await?)
        } else {
            None
        };
        let outcome = self.run_runner(slot, rx, &name, strict.as_ref()).await;
        if let Some(s) = strict {
            s.wall.remove(&self.engine).await;
        }
        outcome
    }

    /// Raise the wall of the runner `name` and see that its limits take effect.
    async fn enclose(&self, name: &str) -> Result<Strict> {
        let host = crate::limits::survey(&self.engine).await?;
        let pool = self.cfg.display_name();
        let cache = runner_cache(&self.cfg, self.cache_up.load(Ordering::Relaxed))
            .map(|c| (crate::cache::container_name(&pool), c.port));
        let cache = cache.as_ref().map(|(name, port)| (name.as_str(), *port));
        let wall = Wall::raise(
            &self.engine,
            name,
            &pool,
            cache,
            &self.cfg.allowed_egress_ports,
        )
        .await?;
        let planned = Limits::plan(&self.cfg, &host, self.runners.load(Ordering::Relaxed));
        match planned
            .verified(
                &self.engine,
                name,
                &pool,
                wall.image(),
                self.cfg.min_free_disk_gb,
            )
            .await
        {
            Ok(limits) => Ok(Strict { wall, limits }),
            Err(e) => {
                wall.remove(&self.engine).await;
                Err(e)
            }
        }
    }

    /// Watch a running `strict` runner until it has to be stopped.
    async fn overrun(&self, name: &str, id: u64) -> Exceeded {
        let minutes = u32::try_from(self.cfg.job_timeout_minutes).unwrap_or(u32::MAX);
        let timeout = self.watch.minute.saturating_mul(minutes);
        let disk = self.cfg.disk_gb.saturating_mul(crate::limits::GIB);
        let mut busy_since = None;
        let mut tick = tokio::time::interval(self.watch.every);
        loop {
            tick.tick().await;
            // An ephemeral runner takes one job, so once busy there is nothing more to ask.
            if busy_since.is_none() && self.gh.get_runner(id).await.is_ok_and(|r| r.busy) {
                busy_since = Some(tokio::time::Instant::now());
            }
            let written = crate::limits::written(&self.engine, name).await;
            let busy = busy_since.map(|t| t.elapsed());
            if let Some(why) = crate::limits::exceeded(timeout, disk, busy, written) {
                return why;
            }
        }
    }

    /// Register a runner, run its container until it ends, and drop the registration.
    async fn run_runner(
        &self,
        slot: usize,
        rx: &mut watch::Receiver<u8>,
        name: &str,
        strict: Option<&Strict>,
    ) -> Result<Outcome> {
        crate::isolation::ensure_private(&self.cfg, &self.engine, &self.gh).await?;

        let jit = self
            .gh
            .generate_jit(name, &self.cfg.labels, self.cfg.runner_group_id)
            .await?;
        let id = jit.runner.id;

        if *rx.borrow() != RUN {
            let _ = self.gh.delete_runner(id).await;
            return Ok(Outcome::Stopped);
        }

        let cached = self.cache_up.load(Ordering::Relaxed);
        let mut child = match self.spawn(name, &jit.encoded_jit_config, strict).await {
            Ok(ch) => ch,
            Err(e) => {
                let _ = self.gh.delete_runner(id).await;
                return Err(e);
            }
        };
        if let Some(o) = child.stdout.take() {
            pipe_logs(o, slot, cached.then(|| self.state.clone()));
        }
        if let Some(e) = child.stderr.take() {
            pipe_logs(e, slot, None);
        }
        self.state.update(slot, |s| {
            s.phase = "running".into();
            s.runner_id = Some(id);
        });
        tracing::info!(slot, runner = %name, id, "runner container started");

        let mut level = *rx.borrow();
        let mut stopped = false;
        let mut rx_closed = false;
        let mut tick = tokio::time::interval(Duration::from_secs(3));
        // A tick that waited out a long job is not made up for in a burst.
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        // Pinned outside the loop: it keeps the job's start time between the other events.
        let overrun = self.overrun(name, id);
        tokio::pin!(overrun);
        let mut exceeded = None;
        let status = loop {
            tokio::select! {
                st = child.wait() => break st,
                why = &mut overrun, if strict.is_some() && exceeded.is_none() => {
                    let why = match why {
                        Exceeded::Time => format!(
                            "stopped: the job ran for {} minutes (job_timeout_minutes)",
                            self.cfg.job_timeout_minutes
                        ),
                        Exceeded::Disk => format!(
                            "stopped: the runner wrote more than {} GiB (disk_gb)",
                            self.cfg.disk_gb
                        ),
                    };
                    tracing::warn!(slot, runner = %name, "{why}");
                    exceeded = Some(why);
                    self.engine.stop(name).await;
                }
                r = rx.changed(), if !rx_closed => {
                    if r.is_err() { rx_closed = true; level = FORCE } else { level = *rx.borrow() }
                    if level >= DRAIN {
                        self.state.update(slot, |s| s.phase = "draining".into());
                    }
                    if level >= FORCE && !stopped {
                        stopped = true;
                        self.engine.stop(name).await;
                    }
                }
                _ = tick.tick(), if exceeded.is_some() || (level >= DRAIN && !stopped) => {
                    // Still running after being told to stop for its limits: tell it again.
                    if exceeded.is_some() {
                        self.engine.stop(name).await;
                        continue;
                    }
                    // Idle runners would wait for a job forever; busy ones are left to finish.
                    if let Ok(r) = self.gh.get_runner(id).await {
                        if !r.busy {
                            stopped = true;
                            self.engine.stop(name).await;
                        }
                    }
                }
            }
        };

        // An ephemeral runner removes itself after one job; this covers every other exit.
        if let Err(e) = self.gh.delete_runner(id).await {
            tracing::debug!(slot, error = %e, "runner cleanup");
        }

        if let Some(why) = exceeded {
            return Ok(Outcome::Failed(why));
        }
        if stopped {
            return Ok(Outcome::Stopped);
        }
        let status = status.map_err(|e| anyhow!("waiting for container failed: {e}"))?;
        if status.success() {
            Ok(Outcome::Job)
        } else {
            Ok(Outcome::Failed(format!("container exited with {status}")))
        }
    }
}

/// The built-in default image's entrypoint has no JIT support, so run the runner
/// binary directly, as the non-root `runner` user (run.sh refuses to run as root).
/// A user-supplied `--user`/`-u` or `--entrypoint` wins; other images are untouched.
fn run_extra_args(image: &str, extra: &[String]) -> Vec<String> {
    let mut args = Vec::new();
    if image == crate::config::DEFAULT_IMAGE {
        let has = |names: &[&str]| {
            extra.iter().any(|a| {
                names
                    .iter()
                    .any(|n| a == n || a.strip_prefix(n).is_some_and(|r| r.starts_with('=')))
            })
        };
        if !has(&["--user", "-u"]) {
            args.extend(["--user".to_string(), "runner".to_string()]);
        }
        if !has(&["--entrypoint"]) {
            args.extend([
                "--entrypoint".to_string(),
                "/actions-runner/run.sh".to_string(),
            ]);
        }
    }
    args.extend_from_slice(extra);
    args
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::github::fake::{FakeGitHub, Visibility};

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn default_image_gets_user_and_entrypoint() {
        let a = run_extra_args(crate::config::DEFAULT_IMAGE, &v(&["--cpus=2"]));
        assert_eq!(
            a,
            v(&[
                "--user",
                "runner",
                "--entrypoint",
                "/actions-runner/run.sh",
                "--cpus=2"
            ])
        );
    }

    #[test]
    fn user_supplied_entrypoint_and_user_win() {
        let extra = v(&["--entrypoint=/x", "-u", "1000"]);
        assert_eq!(run_extra_args(crate::config::DEFAULT_IMAGE, &extra), extra);
        let a = run_extra_args(crate::config::DEFAULT_IMAGE, &v(&["--user=root"]));
        assert_eq!(
            a,
            v(&["--entrypoint", "/actions-runner/run.sh", "--user=root"])
        );
    }

    #[test]
    fn other_images_are_untouched() {
        assert_eq!(
            run_extra_args("my/img:1", &v(&["--cpus=2"])),
            v(&["--cpus=2"])
        );
    }

    #[test]
    fn runners_join_the_cache_only_when_its_server_is_up() {
        let cfg = crate::config::Config::parse(
            "[[repo]]\nrepo = \"a/b\"\n[repo.cache]\nimage = \"srv\"\n",
        )
        .unwrap();
        let repo = &cfg.repos[0];
        assert!(runner_cache(repo, false).is_none());
        assert!(runner_cache(repo, true).is_some());
        let plain = crate::config::Config::parse("[[repo]]\nrepo = \"a/b\"\n").unwrap();
        assert!(runner_cache(&plain.repos[0], true).is_none());
    }

    /// One `run_once` of a pool against a GitHub that refuses registration; returns the error
    /// and what GitHub was asked.
    async fn register(entry: &str, answer: Visibility) -> (String, Vec<String>) {
        let cfg = crate::config::Config::parse(&format!("[[repo]]\nrepo = \"a/b\"\n{entry}"))
            .unwrap()
            .repos
            .remove(0);
        let fake = FakeGitHub::start(answer).await;
        let dir = tempfile::tempdir().unwrap();
        let pool = pool_of(cfg.clone(), fake.client(&cfg), dir.path());
        let (_tx, mut rx) = watch::channel(RUN);
        let err = pool.run_once(0, &mut rx).await.err().expect("refused");
        (format!("{err:#}"), fake.requests())
    }

    fn pool_of(cfg: RepoConfig, gh: GitHub, dir: &std::path::Path) -> Pool {
        Pool {
            backoff: Backoff::default(),
            gh,
            engine: Engine::fake("podman", Some(true)),
            image: cfg.image.clone(),
            state: Arc::new(State::new(dir.join("s.json"), 1, "podman", "img")),
            host: "h".into(),
            cache_dir: Default::default(),
            cache_up: Default::default(),
            runners: Arc::new(AtomicUsize::new(4)),
            watch: Watch {
                every: Duration::from_millis(20),
                minute: Duration::from_millis(1),
            },
            cfg,
        }
    }

    const JIT: &str = "POST /repos/a/b/actions/runners/generate-jitconfig";

    /// `custom`, so that no engine is needed on the way to the registration.
    const VISIBILITY_CHECKED: &str = "isolation = \"custom\"\nnested_containers = true\n";

    #[tokio::test]
    async fn a_public_repo_using_nested_containers_is_never_registered() {
        let (err, asked) = register(VISIBILITY_CHECKED, Visibility::Public).await;
        assert!(err.contains("is public"), "{err}");
        assert_eq!(asked, ["GET /repos/a/b"]);
    }

    #[tokio::test]
    async fn a_private_repo_is_looked_up_right_before_registering() {
        let (_, asked) = register(VISIBILITY_CHECKED, Visibility::Private).await;
        assert_eq!(asked, ["GET /repos/a/b", JIT]);
    }

    /// One job of a pool of `a/b` on a stand-in engine; `marker` is a file that changes how
    /// the stand-in behaves (see tests/fake-engine.sh).
    #[cfg(unix)]
    struct OneJob {
        ok: bool,
        /// Why the run failed.
        why: String,
        /// The engine's calls, one per line, in order.
        calls: Vec<String>,
        rules: String,
        asked: Vec<String>,
        prefix: String,
    }

    #[cfg(unix)]
    impl OneJob {
        async fn run(entry: &str, cache_up: bool, marker: Option<&str>) -> Self {
            let cfg = crate::config::Config::parse(&format!("[[repo]]\nrepo = \"a/b\"\n{entry}"))
                .unwrap()
                .repos
                .remove(0);
            let fake = FakeGitHub::registering().await;
            let dir = tempfile::tempdir().unwrap();
            let bin = dir.path().join("engine");
            std::os::unix::fs::symlink(
                concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-engine.sh"),
                &bin,
            )
            .unwrap();
            for m in marker.iter().flat_map(|m| m.split(' ')) {
                std::fs::write(dir.path().join(m), "").unwrap();
            }
            let mut pool = pool_of(cfg.clone(), fake.client(&cfg), dir.path());
            pool.engine = Engine::fake(bin.to_str().unwrap(), Some(true));
            pool.cache_up.store(cache_up, Ordering::Relaxed);
            let (_tx, mut rx) = watch::channel(RUN);
            let (ok, why) = match pool.run_once(0, &mut rx).await {
                Ok(Outcome::Job) => (true, String::new()),
                Ok(Outcome::Stopped) => (false, "stopped".into()),
                Ok(Outcome::Failed(m)) => (false, m),
                Err(e) => (false, format!("{e:#}")),
            };
            let read = |f: &str| std::fs::read_to_string(dir.path().join(f)).unwrap_or_default();
            Self {
                ok,
                why,
                calls: read("calls").lines().map(String::from).collect(),
                rules: read("rules"),
                asked: fake.requests(),
                prefix: pool.runner_prefix(),
            }
        }

        fn at(&self, what: &str, is: impl Fn(&str) -> bool) -> usize {
            self.calls
                .iter()
                .position(|c| is(c))
                .unwrap_or_else(|| panic!("no {what} in {:#?}", self.calls))
        }

        fn helper(&self) -> usize {
            self.at("helper", |c| c.starts_with("run -d "))
        }

        /// The call that makes the runner's container: `create` when a hook is copied into it
        /// before it starts, `run` otherwise.
        fn runner(&self) -> Option<&String> {
            self.calls.iter().find(|c| is_runner(c))
        }

        fn runner_at(&self) -> usize {
            self.at("runner", is_runner)
        }

        fn helper_name(&self) -> String {
            after(&self.calls[self.helper()], "--name")
        }

        fn helper_is_removed_after(&self, call: usize) -> bool {
            let name = self.helper_name();
            self.calls[call + 1..]
                .iter()
                .any(|c| c.starts_with("rm ") && c.split(' ').any(|w| w == name))
        }
    }

    #[cfg(unix)]
    fn is_runner(call: &str) -> bool {
        call.starts_with("run --rm --name ") || call.starts_with("create --rm --name ")
    }

    /// The word following `flag` in a recorded call.
    #[cfg(unix)]
    fn after(call: &str, flag: &str) -> String {
        let mut words = call.split(' ');
        words
            .find(|w| *w == flag)
            .and_then(|_| words.next())
            .unwrap_or_else(|| panic!("no {flag} in {call}"))
            .to_string()
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_strict_runner_starts_only_after_its_rules_are_confirmed() {
        let job = OneJob::run("", false, None).await;
        assert!(job.ok, "{:#?}", job.calls);
        let load = job.at("rule load", |c| c.contains("nft -f"));
        let confirm = job.at("rule listing", |c| c.contains("nft list"));
        let runner = job.runner_at();
        assert!(job.helper() < load && load < confirm && confirm < runner);
        let hook = job.at("hook copy", |c| c.starts_with("cp "));
        let start = job.at("start", |c| c.starts_with("start --attach "));
        assert!(runner < hook && hook < start, "{:#?}", job.calls);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn the_runner_lives_in_the_helpers_namespaces_and_cannot_change_the_rules() {
        let job = OneJob::run("", false, None).await;
        let helper = &job.calls[job.helper()];
        let name = job.helper_name();
        assert_eq!(after(helper, "--network"), crate::wall::network_name("a/b"));
        assert!(helper.contains(" --userns=nomap "), "{helper}");
        assert!(helper.contains(" --cap-drop all "), "{helper}");
        assert!(helper.contains(" --cap-add NET_ADMIN "), "{helper}");
        let runner = job.runner().expect("a runner");
        assert!(
            runner.contains(&format!(" --network container:{name} ")),
            "{runner}"
        );
        assert!(
            runner.contains(&format!(" --userns=container:{name} ")),
            "{runner}"
        );
        assert!(runner.contains(" --cap-drop NET_ADMIN "), "{runner}");
        assert!(runner.contains(" --cap-drop NET_RAW "), "{runner}");
        assert_eq!(runner.matches("--network").count(), 1, "{runner}");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn the_hosts_addresses_and_the_runners_resolver_reach_the_rules() {
        let job = OneJob::run("", false, None).await;
        assert!(job.rules.contains("203.0.113.7"), "{}", job.rules);
        assert!(job.rules.contains("10.89.0.1"), "{}", job.rules);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn allowed_egress_ports_reach_the_rules_after_inward_rejections() {
        let entry = "allowed_egress_ports = [5432, 3306, 443, 5432]\n";
        let job = OneJob::run(entry, false, None).await;
        assert!(job.ok, "{}", job.why);
        let pos = |parts: &[&str]| {
            job.rules
                .lines()
                .position(|l| parts.iter().all(|p| l.contains(p)))
                .unwrap_or_else(|| panic!("no line with {parts:?} in:\n{}", job.rules))
        };
        let egress = pos(&["tcp dport { 80, 443, 3306, 5432 } accept"]);
        assert!(
            pos(&["meta nfproto ipv6", "reject"]) < egress,
            "{}",
            job.rules
        );
        assert!(pos(&["203.0.113.7", "reject"]) < egress, "{}", job.rules);
        assert!(pos(&["10.0.0.0/8", "reject"]) < egress, "{}", job.rules);
        assert!(pos(&["168.63.129.16", "reject"]) < egress, "{}", job.rules);
    }

    /// Startup cleanup finds leftovers by name prefix and pool label.
    #[cfg(unix)]
    #[tokio::test]
    async fn the_helper_is_removed_with_its_runner_and_can_be_found_after_a_crash() {
        let job = OneJob::run("", false, None).await;
        let start = job.at("start", |c| c.starts_with("start --attach "));
        assert!(job.helper_is_removed_after(start), "{:#?}", job.calls);
        assert!(job.helper_name().starts_with(&job.prefix));
        assert!(job.calls[job.helper()].contains("--label runpool.pool=a/b "));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn no_runner_starts_when_the_rules_are_not_in_place() {
        for marker in ["fail-load", "drop-rules"] {
            let job = OneJob::run("", false, Some(marker)).await;
            assert!(!job.ok, "{marker}");
            assert_eq!(job.runner(), None, "{marker}");
            assert!(job.asked.is_empty(), "{marker}: {:?}", job.asked);
            let load = job.at("rule load", |c| c.contains("nft -f"));
            assert!(
                job.helper_is_removed_after(load),
                "{marker}: {:#?}",
                job.calls
            );
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_strict_runner_without_a_cache_still_gets_its_network_made() {
        let job = OneJob::run("", false, None).await;
        let network = crate::wall::network_name("a/b");
        let made = job.at("network", |c| c == format!("network create {network}"));
        assert!(made < job.helper(), "{:#?}", job.calls);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_missing_helper_image_is_built_before_the_helper_starts() {
        let job = OneJob::run("", false, Some("no-image")).await;
        let built = job.at("build", |c| c.starts_with("build -t runpool-net-helper:"));
        assert!(built < job.helper(), "{:#?}", job.calls);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_strict_runner_reaches_its_own_repositorys_cache() {
        let job = OneJob::run("[repo.cache]\nimage = \"srv\"\n", true, None).await;
        let url = crate::cache::results_url(
            crate::config::Config::parse("[[repo]]\nrepo = \"a/b\"\n[repo.cache]\n")
                .unwrap()
                .repos[0]
                .cache
                .as_ref()
                .unwrap(),
            "a/b",
        );
        let host = crate::cache::container_name("a/b");
        assert!(job.calls[job.helper()].contains(&format!("--add-host {host}:10.89.0.2 ")));
        assert!(
            job.rules
                .contains("ip daddr 10.89.0.2 tcp dport 3000 accept"),
            "{}",
            job.rules
        );
        let runner = job.runner().expect("a runner");
        assert!(
            runner.contains(&format!("ACTIONS_RESULTS_URL={url} ")),
            "{runner}"
        );
        assert_eq!(runner.matches("--network").count(), 1, "{runner}");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_custom_runner_has_no_helper_and_joins_its_own_repositorys_cache_network() {
        let job = OneJob::run(
            "isolation = \"custom\"\n[repo.cache]\nimage = \"srv\"\n",
            true,
            None,
        )
        .await;
        assert!(job.ok, "{:#?}", job.calls);
        assert!(!job
            .calls
            .iter()
            .any(|c| c.starts_with("run -d ") || c.contains("nft")));
        let runner = job.runner().expect("a runner");
        assert_eq!(after(runner, "--network"), crate::wall::network_name("a/b"));
        assert!(!runner.contains("--userns"), "{runner}");
        assert!(!runner.contains("--cap-drop"), "{runner}");
    }

    /// The stand-in has 8 CPUs and 16 GiB, shared by the 4 runners of `pool_of`.
    #[cfg(unix)]
    const MEMORY: u64 = ((16 << 30) - (16 << 30) / 10) / 4;

    #[cfg(unix)]
    fn limit_flags() -> [String; 3] {
        [
            format!(" --memory={MEMORY}b "),
            " --pids-limit=4096 ".into(),
            " --cpus=2 ".into(),
        ]
    }

    /// Read back from the cgroup of a container made with the same limits.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_strict_runner_gets_limits_that_were_seen_to_take_effect() {
        let job = OneJob::run("", false, None).await;
        assert!(job.ok, "{}: {:#?}", job.why, job.calls);
        let probe = job.at("probe", |c| c.contains("memory.max"));
        assert!(probe < job.runner_at(), "{:#?}", job.calls);
        let runner = job.runner().expect("a runner");
        for flag in limit_flags() {
            assert!(job.calls[probe].contains(&flag), "{}", job.calls[probe]);
            assert!(runner.contains(&flag), "{runner}");
        }
    }

    /// `low-pids`: the engine's own default is left in place of the limit asked for.
    #[cfg(unix)]
    #[tokio::test]
    async fn no_runner_starts_when_the_memory_or_process_limit_has_no_effect() {
        for (marker, names) in [("no-memory", "memory"), ("low-pids", "process")] {
            let job = OneJob::run("", false, Some(marker)).await;
            assert!(!job.ok && job.why.contains(names), "{marker}: {}", job.why);
            assert_eq!(job.runner(), None, "{marker}");
            assert!(job.asked.is_empty(), "{marker}: {:?}", job.asked);
            job.at("probe", |c| c.contains("memory.max"));
            // Refusing before the helper is started leaves nothing to remove.
            if job.calls.iter().any(|c| c.starts_with("run -d ")) {
                assert!(
                    job.helper_is_removed_after(job.helper()),
                    "{:#?}",
                    job.calls
                );
            }
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_runner_goes_on_without_a_cpu_limit_that_has_no_effect() {
        for marker in ["cpu-ignored", "cpu-refused"] {
            let job = OneJob::run("", false, Some(marker)).await;
            assert!(job.ok, "{marker}: {}", job.why);
            let runner = job.runner().expect("a runner");
            assert!(!runner.contains("--cpus"), "{marker}: {runner}");
            assert!(runner.contains(" --pids-limit=4096 "), "{runner}");
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn no_runner_starts_when_the_disk_is_nearly_full() {
        let job = OneJob::run("", false, Some("disk-full")).await;
        assert!(!job.ok && job.why.contains("free"), "{}", job.why);
        assert_eq!(job.runner(), None);
        assert!(job.asked.is_empty(), "{:?}", job.asked);
        let probe = job.at("probe", |c| c.contains("memory.max"));
        assert!(job.helper_is_removed_after(probe), "{:#?}", job.calls);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_stop_that_fails_is_tried_again() {
        let job = OneJob::run("disk_gb = 30\n", false, Some("big-disk stop-fails")).await;
        let stops = job.calls.iter().filter(|c| c.starts_with("stop ")).count();
        assert_eq!(stops, 2, "{:#?}", job.calls);
    }

    /// The stand-in's `slow` job ends only when it is stopped, and GitHub says it is busy.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_job_that_runs_too_long_is_stopped() {
        let job = OneJob::run("job_timeout_minutes = 100\n", false, Some("slow")).await;
        assert!(!job.ok && job.why.contains("100 minutes"), "{}", job.why);
        job.at("stop", |c| c.starts_with("stop "));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_runner_that_writes_too_much_is_stopped() {
        let job = OneJob::run("", false, Some("big-disk")).await;
        assert!(!job.ok && job.why.contains("30 GiB"), "{}", job.why);
        job.at("stop", |c| c.starts_with("stop "));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_custom_runner_is_neither_limited_nor_checked() {
        let job = OneJob::run("isolation = \"custom\"\n", false, Some("no-memory")).await;
        assert!(job.ok, "{}", job.why);
        let runner = job.runner().expect("a runner");
        for flag in ["--memory", "--pids-limit", "--cpus"] {
            assert!(!runner.contains(flag), "{runner}");
        }
    }

    #[test]
    fn nested_containers_gives_the_runner_what_inner_containers_need() {
        let parse = |t: &str| {
            crate::config::Config::parse(&format!("[[repo]]\nrepo = \"a/b\"\nimage = \"i\"\n{t}"))
                .unwrap()
                .repos
                .remove(0)
        };
        let args = |t: &str| {
            let cfg = parse(t);
            let gh = GitHub::new("http://127.0.0.1:1", cfg.scope().unwrap(), "t".into()).unwrap();
            let dir = tempfile::tempdir().unwrap();
            pool_of(cfg, gh, dir.path()).runner_args().0
        };
        let hook = "ACTIONS_RUNNER_HOOK_JOB_STARTED=/runpool-job-started.sh";
        assert_eq!(
            args("nested_containers = true\n"),
            v(&[
                "--security-opt",
                "label=disable",
                "--device",
                "/dev/fuse",
                "-e",
                hook
            ])
        );
        assert_eq!(args(""), v(&["-e", hook]));
    }

    /// What a pool asked of the engine to start one runner.
    #[cfg(target_os = "linux")]
    struct Started {
        dir: tempfile::TempDir,
        result: Result<()>,
    }

    #[cfg(target_os = "linux")]
    impl Started {
        const HOOK: &'static str = "ACTIONS_RUNNER_HOOK_JOB_STARTED=/runpool-job-started.sh";

        async fn new(entry: &str, cache_up: bool, copy_fails: bool) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let engine = dir.path().join("podman");
            let script = concat!(env!("CARGO_MANIFEST_DIR"), "/src/testdata/fake-engine.sh");
            std::os::unix::fs::symlink(script, &engine).unwrap();
            if copy_fails {
                std::fs::write(dir.path().join("fail-cp"), "").unwrap();
            }
            let cfg = crate::config::Config::parse(&format!(
                "[[repo]]\nrepo = \"a/b\"\nimage = \"i\"\ncommand = [\"./go\"]\n{entry}"
            ))
            .unwrap()
            .repos
            .remove(0);
            let gh = GitHub::new("http://127.0.0.1:1", cfg.scope().unwrap(), "t".into()).unwrap();
            let mut pool = pool_of(cfg, gh, dir.path());
            pool.engine = Engine::fake(engine.to_str().unwrap(), Some(true));
            pool.cache_up.store(cache_up, Ordering::SeqCst);
            let result = match pool.spawn("r1", "secret-jit", None).await {
                Ok(mut child) => {
                    child.wait().await.unwrap();
                    Ok(())
                }
                Err(e) => Err(e),
            };
            Self { dir, result }
        }

        fn read(&self, name: &str) -> String {
            std::fs::read_to_string(self.dir.path().join(name)).unwrap_or_default()
        }

        fn calls(&self) -> Vec<String> {
            self.read("calls").lines().map(String::from).collect()
        }

        /// The arguments the container was made with.
        fn container(&self) -> Vec<String> {
            let made = if self.calls().iter().any(|c| c == "create") {
                "create.args"
            } else {
                "run.args"
            };
            self.read(made).lines().map(String::from).collect()
        }

        /// The arguments only name the variable, so the value has to come with that call.
        fn assert_jit_reached_the_container(&self) {
            let made = self.container();
            assert!(
                made.windows(2)
                    .any(|w| w == ["-e", "ACTIONS_RUNNER_INPUT_JITCONFIG"]),
                "{made:?}"
            );
            assert_eq!(self.read("jitconfig"), "secret-jit");
        }

        /// Run the hook that was copied into the container against a pull request from `head`.
        fn job_from(&self, head: &str) -> Vec<crate::hook::harness::Run> {
            let event = self.dir.path().join("event.json");
            let payload =
                format!(r#"{{"pull_request":{{"head":{{"repo":{{"full_name":"{head}"}}}}}}}}"#);
            std::fs::write(&event, payload).unwrap();
            let env = [
                ("GITHUB_EVENT_NAME", "pull_request"),
                ("GITHUB_EVENT_PATH", event.to_str().unwrap()),
                ("GITHUB_REPOSITORY", "a/b"),
            ];
            crate::hook::harness::SHELLS
                .iter()
                .map(|s| crate::hook::harness::run(s, &self.dir.path().join("copied"), &env))
                .collect()
        }
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_strict_runner_starts_with_the_hook_that_stops_forks() {
        use std::os::unix::fs::PermissionsExt;
        let s = Started::new("", false, false).await;
        s.result.as_ref().unwrap();
        assert_eq!(
            s.calls(),
            ["create", "cp", "start"],
            "copied before it starts"
        );
        assert!(s.container().iter().any(|a| a == Started::HOOK));
        assert_eq!(s.read("copied-to"), "/runpool-job-started.sh\n");
        // The runner is not the file's owner, so others must be able to read it.
        let mode = std::fs::metadata(s.dir.path().join("copied"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o004, 0o004, "{mode:o}");
        assert!(s.job_from("outsider/b").iter().all(|r| r.worker_killed));
        assert!(s.job_from("a/b").iter().all(|r| r.passed));
        // The image starts the way it always did, and the secret stays out of the arguments.
        let made = s.container();
        assert!(!made.iter().any(|a| a == "--entrypoint"), "{made:?}");
        assert_eq!(made[made.len() - 2..], ["i", "./go"]);
        assert!(!made.iter().any(|a| a.contains("secret-jit")));
        s.assert_jit_reached_the_container();
    }

    /// The cache changes how the runner starts, which must not cost it the guard.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_strict_runner_with_a_cache_still_stops_forks() {
        let s = Started::new("[repo.cache]\nimage = \"srv\"\n", true, false).await;
        s.result.as_ref().unwrap();
        assert_eq!(s.calls(), ["create", "cp", "start"]);
        assert!(s.container().iter().any(|a| a == Started::HOOK));
        assert!(s.job_from("outsider/b").iter().all(|r| r.worker_killed));
        assert!(s.job_from("a/b").iter().all(|r| r.passed));
        s.assert_jit_reached_the_container();
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_strict_runner_without_the_hook_is_never_started() {
        let s = Started::new("", false, true).await;
        assert!(s.result.is_err());
        assert_eq!(s.calls(), ["create", "cp", "rm"]);
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_custom_runner_gets_no_guard() {
        let s = Started::new("isolation = \"custom\"\n", false, false).await;
        s.result.as_ref().unwrap();
        assert_eq!(s.calls(), ["run"]);
        s.assert_jit_reached_the_container();
        assert!(!s.container().iter().any(|a| a == Started::HOOK));
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_custom_runner_with_a_cache_gets_the_warning_hook_only() {
        let entry = "isolation = \"custom\"\n[repo.cache]\nimage = \"srv\"\n";
        let s = Started::new(entry, true, false).await;
        s.result.as_ref().unwrap();
        assert_eq!(s.calls(), ["create", "cp", "start"]);
        // The start script points the runner at it only when the cache is out of reach.
        assert!(!s.container().iter().any(|a| a == Started::HOOK));
        assert!(s.job_from("outsider/b").iter().all(|r| r.passed));
    }

    #[test]
    fn backoff_grows_and_caps() {
        let d = |f| backoff_delay(f, 2, 300, 0.0).as_secs();
        assert_eq!(d(1), 2);
        assert_eq!(d(2), 4);
        assert_eq!(d(3), 8);
        assert_eq!(d(9), 300);
        assert_eq!(d(500), 300);
    }

    #[test]
    fn backoff_jitter_bounded() {
        let d = backoff_delay(1, 4, 300, 1.0).as_secs_f64();
        assert!((4.0..=5.0).contains(&d));
    }

    #[test]
    fn sanitize_names() {
        assert_eq!(sanitize("My PC.local"), "my-pc-local");
        assert_eq!(sanitize("..."), "host");
    }

    #[test]
    fn rand_suffix_shape() {
        let s = rand_suffix();
        assert_eq!(s.len(), 6);
        assert!(s.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
