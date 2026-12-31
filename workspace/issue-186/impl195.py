def sub(f,a,b,c=1):
    s=open(f).read(); assert s.count(a)==c,(f,a,s.count(a)); open(f,'w').write(s.replace(a,b))

f='src/limits.rs'
s=open(f).read()
tests=s[s.index('#[cfg(test)]'):]
open(f,'w').write('''//! What a `strict` runner may use of the machine: CPU, memory, processes, time and disk.

use crate::config::RepoConfig;
use crate::engine::{Engine, POOL_LABEL};
use anyhow::{bail, Context, Result};
use std::time::Duration;

const MIB: u64 = 1 << 20;
pub const GIB: u64 = 1 << 30;

/// What the engine has, in a podman machine the machine's and not the computer's.
pub struct Host {
    pub cpus: u64,
    pub memory: u64,
}

/// The engine's size, asked right before a runner starts; refused when its disk has less than
/// `min_free_disk_gb` left.
pub async fn survey(engine: &Engine, repo: &RepoConfig) -> Result<Host> {
    let format = "{{.Host.CPUs}} {{.Host.MemTotal}} {{.Store.GraphRootAllocated}} \\
                  {{.Store.GraphRootUsed}}";
    let said = engine.stdout(&["info", "--format", format], None).await?;
    let numbers: Vec<u64> = said
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .with_context(|| format!("cannot read the engine's size from {said:?}"))?;
    let [cpus, memory, disk, used] = numbers[..] else {
        bail!("cannot read the engine's size from {said:?}");
    };
    let free = disk.saturating_sub(used);
    if free < repo.min_free_disk_gb.saturating_mul(GIB) {
        bail!(
            "the engine's disk has {} MiB free, less than min_free_disk_gb = {}, so no runner \\
             is started",
            free / MIB,
            repo.min_free_disk_gb
        );
    }
    Ok(Host { cpus, memory })
}

/// The limits one runner container is started with.
#[derive(Debug, PartialEq, Eq)]
pub struct Limits {
    pub memory: u64,
    pub pids: u64,
    /// `None`: CPU limits do not take effect here.
    pub cpus: Option<u64>,
}

impl Limits {
    /// The limits of one of `runners` runners that share `host`.
    pub fn plan(repo: &RepoConfig, host: &Host, runners: usize) -> Self {
        let runners = (runners as u64).max(1);
        let reserved = (host.memory / 10).max(GIB);
        let memory = match repo.memory_mb {
            Some(mb) => mb.saturating_mul(MIB),
            None => (host.memory.saturating_sub(reserved) / runners).max(512 * MIB),
        };
        let cpus = repo.cpus.map_or(host.cpus / runners, u64::from);
        Self {
            memory,
            pids: repo.pids,
            cpus: Some(cpus.min(host.cpus).max(1)),
        }
    }

    /// The `run` arguments that ask for these limits.
    pub fn args(&self) -> Vec<String> {
        let mut args = vec![
            format!("--memory={}b", self.memory),
            format!("--pids-limit={}", self.pids),
        ];
        args.extend(self.cpus.map(|c| format!("--cpus={c}")));
        args
    }

    /// These limits as far as they take effect, read from the cgroup of a container made with
    /// them: an engine may accept a limit and silently not apply it, whatever `info` lists.
    /// Without the memory or process limit this is an error; without the CPU limit it is not.
    pub async fn verified(
        mut self,
        engine: &Engine,
        runner: &str,
        pool: &str,
        image: &str,
    ) -> Result<Self> {
        let seen = match self.read_back(engine, runner, pool, image).await {
            // An engine without the CPU controller refuses `--cpus` outright.
            Err(e) if self.cpus.is_some() => {
                tracing::warn!(error = %e, "no container with a CPU limit; going on without it");
                self.cpus = None;
                self.read_back(engine, runner, pool, image).await
            }
            seen => seen,
        }
        .context("cannot check the resource limits, so no runner is started")?;
        let value = |file: &str| {
            seen.lines()
                .find_map(|l| l.strip_prefix(file))
                .map_or("", str::trim)
        };
        for (file, name, asked) in [
            ("memory.max", "memory", self.memory),
            ("pids.max", "process", self.pids),
        ] {
            // Not merely "not max": an ignored `--pids-limit` leaves the engine's own default.
            if !value(file).parse::<u64>().is_ok_and(|v| v <= asked) {
                bail!(
                    "the {name} limit does not take effect ({file} is {:?}, asked for {asked}), \\
                     so no runner is started",
                    value(file)
                );
            }
        }
        if let Some(cpus) = self.cpus {
            let mut max = value("cpu.max").split(' ').map(str::parse::<u64>);
            let applied = matches!(
                (max.next(), max.next()),
                (Some(Ok(quota)), Some(Ok(period))) if quota <= cpus.saturating_mul(period)
            );
            if !applied {
                tracing::warn!(
                    cpu_max = value("cpu.max"),
                    "the CPU limit does not take effect; going on without it"
                );
                self.cpus = None;
            }
        }
        Ok(self)
    }

    async fn read_back(
        &self,
        engine: &Engine,
        runner: &str,
        pool: &str,
        image: &str,
    ) -> Result<String> {
        // The runner's prefix and label, so that a leftover is removed with the orphans.
        let name = format!("{runner}-probe");
        let label = format!("{POOL_LABEL}={pool}");
        let limits = self.args();
        let mut args = vec!["run", "--rm", "--userns=nomap", "--network", "none"];
        args.extend(["--cap-drop", "all", "--name", &name, "--label", &label]);
        args.extend(limits.iter().map(String::as_str));
        let read = "cd /sys/fs/cgroup && for f in memory.max pids.max cpu.max; \\
                    do echo \\"$f $(cat $f)\\"; done";
        args.extend([image, "sh", "-c", read]);
        engine.stdout(&args, None).await
    }
}

/// The bytes a container has written to its own layer; volumes are not in it.
pub async fn written(engine: &Engine, container: &str) -> Option<u64> {
    let args = [
        "container",
        "inspect",
        "--size",
        "--format",
        "{{.SizeRw}}",
        container,
    ];
    engine
        .stdout(&args, None)
        .await
        .and_then(|out| out.trim().parse().context("not a size"))
        .inspect_err(|e| tracing::warn!(%container, error = %e, "cannot tell its disk use"))
        .ok()
}

/// Why a runner has to be stopped.
#[derive(Debug, PartialEq, Eq)]
pub enum Exceeded {
    Time,
    Disk,
}

/// Whether a runner has to be stopped: its job has run for `busy` (`None`: it has none), or
/// its container has written `written` bytes (`None`: unknown).
pub fn exceeded(
    job_timeout: Duration,
    disk: u64,
    busy: Option<Duration>,
    written: Option<u64>,
) -> Option<Exceeded> {
    if busy.is_some_and(|b| b >= job_timeout) {
        Some(Exceeded::Time)
    } else {
        written.filter(|w| *w > disk).map(|_| Exceeded::Disk)
    }
}

'''+tests)

f='src/config.rs'
sub(f,'''    #[allow(dead_code)] // Until the implementation calls it.
    pub fn runner_count(&self) -> usize {
        0
''','''    pub fn runner_count(&self) -> usize {
        self.repos
            .iter()
            .filter(|r| r.enabled)
            .fold(0, |n, r| n.saturating_add(r.size))
''')
sub(f,'''        if self.labels.is_empty() {''','''        for (key, value) in [
            ("cpus", self.cpus.map(u64::from)),
            ("memory_mb", self.memory_mb),
            ("pids", Some(self.pids)),
            ("job_timeout_minutes", Some(self.job_timeout_minutes)),
            ("disk_gb", Some(self.disk_gb)),
        ] {
            if value == Some(0) {
                bail!("{key} must be at least 1");
            }
        }
        if self.labels.is_empty() {''')
sub(f,'''# isolation = "strict"
# Lets''','''# isolation = "strict"
# Limits of each "strict" runner ("custom" has none; see README, "Limits of a strict
# runner"). No runner starts where the memory or process limit does not take effect.
# cpus = 2                   # default: the engine's CPUs / runners of all pools, at least 1
# memory_mb = 4096           # default: the engine's memory less a tenth (at least 1 GiB),
#                            # / runners of all pools, at least 512
# pids = 4096
# job_timeout_minutes = 360
# disk_gb = 30               # written by one runner's container before it is stopped
# min_free_disk_gb = 10      # free space needed to start a runner; 0 does not check
# Lets''')

f='src/wall.rs'
w=open(f).read()
print(w[w.index('pub struct Wall'):w.index('pub struct Wall')+200])

f='src/pool.rs'
sub(f,'''    #[allow(dead_code)] // Until the implementation reads it.
    pub runners''','''    pub runners''')
sub(f,'''    #[allow(dead_code)] // Until the implementation reads it.
    pub watch''','''    pub watch''')
sub(f,'''#[allow(dead_code)] // Until the implementation reads it.
pub struct Watch''','''pub struct Watch''')
sub(f,'''enum Outcome {''','''/// What a `strict` runner is started inside.
struct Strict {
    wall: Wall,
    limits: Limits,
}

enum Outcome {''')
sub(f,'''        wall: Option<&Wall>,
    ) -> Result<tokio::process::Child> {''','''        strict: Option<&Strict>,
    ) -> Result<tokio::process::Child> {''')
sub(f,'''        if let Some(wall) = wall {
            run_args.extend(wall.runner_args());
        }''','''        if let Some(s) = strict {
            run_args.extend(s.wall.runner_args());
            run_args.extend(s.limits.args());
        }''')
a=open(f).read()
start=a.index('        // Raised before anything is registered: without')
end=a.index('    /// Register a runner, run its container until')
a=a[:start]+'''        // Before anything is registered: without its rules and limits there is no runner.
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
        let host = crate::limits::survey(&self.engine, &self.cfg).await?;
        let pool = self.cfg.display_name();
        let cache = runner_cache(&self.cfg, self.cache_up.load(Ordering::Relaxed))
            .map(|c| (crate::cache::container_name(&pool), c.port));
        let cache = cache.as_ref().map(|(name, port)| (name.as_str(), *port));
        let wall = Wall::raise(&self.engine, name, &pool, cache).await?;
        let planned = Limits::plan(&self.cfg, &host, self.runners.load(Ordering::Relaxed));
        match planned
            .verified(&self.engine, name, &pool, wall.image())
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

'''+a[end:]
open(f,'w').write(a)
sub(f,'''        wall: Option<&Wall>,
    ) -> Result<Outcome> {''','''        strict: Option<&Strict>,
    ) -> Result<Outcome> {''')
sub(f,'self.spawn(name, &jit.encoded_jit_config, wall)','self.spawn(name, &jit.encoded_jit_config, strict)')
sub(f,'''        let status = loop {
            tokio::select! {
                st = child.wait() => break st,''','''        // Pinned outside the loop: it keeps the job's start time between the other events.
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
                }''')
sub(f,'''        if stopped {
            return Ok(Outcome::Stopped);''','''        if let Some(why) = exceeded {
            return Ok(Outcome::Failed(why));
        }
        if stopped {
            return Ok(Outcome::Stopped);''')
sub(f,'use crate::config::','use crate::limits::{Exceeded, Limits};\nuse crate::config::') if open(f).read().count('use crate::config::')==1 else None

f='src/daemon.rs'
sub(f,'''    pub backoff: Backoff,
}''','''    pub backoff: Backoff,
    /// Runners of all enabled pools, kept current while the daemon runs.
    pub runners: Arc<AtomicUsize>,
}''')
sub(f,'            runners: Default::default(),\n            watch','            runners: globals.runners.clone(),\n            watch')
sub(f,'''    started: Instant,
    shutting_down: AtomicBool,''','''    started: Instant,
    shutting_down: AtomicBool,
    /// Shared with every pool (see [`Globals::runners`]).
    runners: Arc<AtomicUsize>,''')
sub(f,'''        Arc::new(Self {
            factory,''','''        let runners = Arc::new(AtomicUsize::new(config.runner_count()));
        Arc::new(Self {
            runners,
            factory,''')
sub(f,'''        if self.shutting_down.load(Ordering::SeqCst) {
            return None;
        }
        let want''','''        // Every change of the configuration comes through here.
        self.runners
            .store(g.config.runner_count(), Ordering::Relaxed);
        if self.shutting_down.load(Ordering::SeqCst) {
            return None;
        }
        let want''')
sub(f,'''                    backoff: g.config.backoff.clone(),
                };''','''                    backoff: g.config.backoff.clone(),
                    runners: self.runners.clone(),
                };''')
sub(f,'''        /// How long `start` takes, to stand in for an image build.''','''        /// The runner count the last started pool was handed.
        pub runners: StdMutex<Arc<AtomicUsize>>,
        /// How long `start` takes, to stand in for an image build.''')
sub(f,'async fn start(&self, repo: &RepoConfig, _g: &Globals) -> Result<Arc<PoolHandle>> {\n','async fn start(&self, repo: &RepoConfig, g: &Globals) -> Result<Arc<PoolHandle>> {\n            *self.runners.lock().unwrap() = g.runners.clone();\n')
sub(f,'''    fn repo_with(extra: &str) -> RepoConfig {''','''    #[tokio::test]
    async fn pools_are_told_how_many_runners_share_the_machine() {
        let fake = Arc::new(FakeFactory::default());
        let config = Config::parse(
            "[[repo]]\\nrepo = \\"a/b\\"\\nsize = 2\\n[[repo]]\\nrepo = \\"c/d\\"\\nsize = 3\\n",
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
        daemon.set_enabled("c/d", false).await.unwrap();
        assert_eq!(runners.load(Ordering::Relaxed), 2);
    }

    fn repo_with(extra: &str) -> RepoConfig {''')

sub('src/main.rs','        runners: Default::default(),','        runners: Arc::new(size.into()),')
sub('src/main.rs','    let pool = Arc::new(pool::Pool {','    // `up` runs this one pool, so it has the machine to itself.\n    let size = repo.size;\n    let pool = Arc::new(pool::Pool {')
