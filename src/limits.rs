//! What a `strict` runner may use of the machine: CPU, memory, processes, time and disk.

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

/// The engine's size, asked right before a runner starts.
pub async fn survey(engine: &Engine) -> Result<Host> {
    let format = "{{.Host.CPUs}} {{.Host.MemTotal}}";
    let said = engine.stdout(&["info", "--format", format], None).await?;
    let numbers: Vec<u64> = said
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .with_context(|| format!("cannot read the engine's size from {said:?}"))?;
    let [cpus, memory] = numbers[..] else {
        bail!("cannot read the engine's size from {said:?}");
    };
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
    /// The same container tells the free disk space, and less than `min_free_disk_gb` of it is
    /// an error too.
    pub async fn verified(
        mut self,
        engine: &Engine,
        runner: &str,
        pool: &str,
        image: &str,
        min_free_disk_gb: u64,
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
        if min_free_disk_gb > 0 {
            let kib: u64 = value("disk.avail").parse().with_context(|| {
                format!("cannot tell the engine's free disk space from {seen:?}")
            })?;
            let free = kib.saturating_mul(1024);
            if free < min_free_disk_gb.saturating_mul(GIB) {
                bail!(
                    "the engine's disk has {} MiB free, less than min_free_disk_gb = \
                     {min_free_disk_gb}, so no runner is started",
                    free / MIB
                );
            }
        }
        for (file, name, asked) in [
            ("memory.max", "memory", self.memory),
            ("pids.max", "process", self.pids),
        ] {
            // Not merely "not max": an ignored `--pids-limit` leaves the engine's own default.
            if !value(file).parse::<u64>().is_ok_and(|v| v <= asked) {
                bail!(
                    "the {name} limit does not take effect ({file} is {:?}, asked for {asked}), \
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
        // Free space is what `df` calls available: `info` counts the blocks reserved for
        // root as free, and a rootless runner cannot write those. In KiB.
        let read = "cd /sys/fs/cgroup && for f in memory.max pids.max cpu.max; \
                    do echo \"$f $(cat $f)\"; done; \
                    echo \"disk.avail $(df -P -k / | awk 'NR==2 {print $4}')\"";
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

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(entry: &str) -> RepoConfig {
        crate::config::Config::parse(&format!("[[repo]]\nrepo = \"a/b\"\n{entry}"))
            .unwrap()
            .repos
            .remove(0)
    }

    const HOST: Host = Host {
        cpus: 8,
        memory: 20 * GIB,
    };

    /// A tenth of the memory, and at least 1 GiB, is left to the machine itself.
    #[test]
    fn the_runners_share_the_machine() {
        let l = Limits::plan(&repo(""), &HOST, 4);
        assert_eq!(
            l,
            Limits {
                memory: 18 * GIB / 4,
                pids: 4096,
                cpus: Some(2),
            }
        );
        let small = Host {
            cpus: 8,
            memory: 5 * GIB,
        };
        assert_eq!(Limits::plan(&repo(""), &small, 4).memory, GIB);
    }

    #[test]
    fn a_share_never_drops_below_one_cpu_and_512_mib() {
        let l = Limits::plan(&repo(""), &HOST, 100);
        assert_eq!((l.cpus, l.memory), (Some(1), 512 * MIB));
    }

    #[test]
    fn the_configuration_overrides_the_shares() {
        let set = repo("cpus = 6\nmemory_mb = 3000\npids = 200\n");
        assert_eq!(
            Limits::plan(&set, &HOST, 4),
            Limits {
                memory: 3000 * MIB,
                pids: 200,
                cpus: Some(6),
            }
        );
        // The engine refuses more CPUs than there are.
        assert_eq!(Limits::plan(&repo("cpus = 64\n"), &HOST, 1).cpus, Some(8));
    }

    const HOUR: Duration = Duration::from_secs(3600);

    #[test]
    fn a_job_is_stopped_once_it_has_run_too_long() {
        let after = |busy| exceeded(6 * HOUR, GIB, busy, Some(0));
        assert!(after(Some(6 * HOUR)).is_some());
        assert_eq!(after(Some(5 * HOUR)), None);
        assert_eq!(after(None), None, "an idle runner has no job to time");
    }

    #[test]
    fn a_runner_is_stopped_once_it_has_written_too_much() {
        let after = |written| exceeded(HOUR, GIB, None, written);
        assert!(after(Some(GIB + 1)).is_some());
        assert_eq!(after(Some(GIB)), None);
        assert_eq!(after(None), None);
    }
}
