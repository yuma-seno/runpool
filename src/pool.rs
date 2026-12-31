//! The pool: N slots, each looping "register JIT runner -> run container -> discard".

use crate::config::{Backoff, RepoConfig};
use crate::engine::Engine;
use crate::github::{retry_after_of, GitHub};
use crate::state::State;
use anyhow::{anyhow, Result};
use std::sync::atomic::{AtomicBool, Ordering};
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
    /// joins the shared network and starts through the script that points it at the server.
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
        if !args
            .iter()
            .any(|a| a == "--network" || a.starts_with("--network="))
        {
            args.extend(["--network".to_string(), crate::cache::NETWORK.to_string()]);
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
    async fn spawn(&self, name: &str, jit: &str) -> Result<tokio::process::Child> {
        let (run_args, command, hook) = self.runner_args();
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

        crate::isolation::ensure_private(&self.cfg, &self.engine, &self.gh).await?;

        let jit = self
            .gh
            .generate_jit(&name, &self.cfg.labels, self.cfg.runner_group_id)
            .await?;
        let id = jit.runner.id;

        if *rx.borrow() != RUN {
            let _ = self.gh.delete_runner(id).await;
            return Ok(Outcome::Stopped);
        }

        let cached = self.cache_up.load(Ordering::Relaxed);
        let mut child = match self.spawn(&name, &jit.encoded_jit_config).await {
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
        let status = loop {
            tokio::select! {
                st = child.wait() => break st,
                r = rx.changed(), if !rx_closed => {
                    if r.is_err() { rx_closed = true; level = FORCE } else { level = *rx.borrow() }
                    if level >= DRAIN {
                        self.state.update(slot, |s| s.phase = "draining".into());
                    }
                    if level >= FORCE && !stopped {
                        stopped = true;
                        self.engine.stop(&name).await;
                    }
                }
                _ = tick.tick(), if level >= DRAIN && !stopped => {
                    // Idle runners would wait for a job forever; busy ones are left to finish.
                    if let Ok(r) = self.gh.get_runner(id).await {
                        if !r.busy {
                            stopped = true;
                            self.engine.stop(&name).await;
                        }
                    }
                }
            }
        };

        // An ephemeral runner removes itself after one job; this covers every other exit.
        if let Err(e) = self.gh.delete_runner(id).await {
            tracing::debug!(slot, error = %e, "runner cleanup");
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
            cfg,
        }
    }

    const JIT: &str = "POST /repos/a/b/actions/runners/generate-jitconfig";

    #[tokio::test]
    async fn a_public_repo_using_nested_containers_is_never_registered() {
        let (err, asked) = register("nested_containers = true\n", Visibility::Public).await;
        assert!(err.contains("is public"), "{err}");
        assert_eq!(asked, ["GET /repos/a/b"]);
    }

    #[tokio::test]
    async fn a_private_repo_is_looked_up_right_before_registering() {
        let (_, asked) = register("nested_containers = true\n", Visibility::Private).await;
        assert_eq!(asked, ["GET /repos/a/b", JIT]);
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
            let result = match pool.spawn("r1", "secret-jit").await {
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
