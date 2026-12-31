import re
def sub(f,a,b,c=1):
    s=open(f).read(); assert s.count(a)>=1,(f,a); open(f,'w').write(s.replace(a,b,c))

f='src/config.rs'
sub(f,'''    #[serde(default = "default_prefix")]
    pub name_prefix''','''    /// The limits below apply to `strict` runners only. Unset: an equal share of the
    /// engine's CPUs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpus: Option<u32>,
    /// MiB. Unset: an equal share of the engine's memory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_mb: Option<u64>,
    #[serde(default = "default_pids")]
    pub pids: u64,
    #[serde(default = "default_job_timeout")]
    pub job_timeout_minutes: u64,
    /// GiB a runner container may write before it is stopped.
    #[serde(default = "default_disk_gb")]
    pub disk_gb: u64,
    /// GiB that must be free for a new runner to start.
    #[serde(default = "default_min_free_disk_gb")]
    pub min_free_disk_gb: u64,
    #[serde(default = "default_prefix")]
    pub name_prefix''')
sub(f,'''fn default_cache_port''','''fn default_pids() -> u64 {
    4096
}

fn default_job_timeout() -> u64 {
    360
}

fn default_disk_gb() -> u64 {
    30
}

fn default_min_free_disk_gb() -> u64 {
    10
}

fn default_cache_port''')
sub(f,'''impl Config {
''','''impl Config {
    /// How many runners the enabled pools keep, all of them on the same machine.
    pub fn runner_count(&self) -> usize {
        0
    }

''')
sub(f,'''    #[test]
    fn template_parses_as_current_format''','''    #[test]
    fn resource_limits_have_defaults_and_can_be_changed() {
        let c = Config::parse(&one("")).unwrap();
        let r = &c.repos[0];
        assert_eq!((r.cpus, r.memory_mb, r.pids), (None, None, 4096));
        assert_eq!(
            (r.job_timeout_minutes, r.disk_gb, r.min_free_disk_gb),
            (360, 30, 10)
        );
        let c = Config::parse(&one("cpus = 3\\nmemory_mb = 2048\\npids = 100\\n")).unwrap();
        let r = &c.repos[0];
        assert_eq!((r.cpus, r.memory_mb, r.pids), (Some(3), Some(2048), 100));
    }

    #[test]
    fn a_limit_of_zero_is_refused() {
        for key in [
            "cpus",
            "memory_mb",
            "pids",
            "job_timeout_minutes",
            "disk_gb",
        ] {
            let err = Config::parse(&one(&format!("{key} = 0\\n"))).unwrap_err();
            assert!(format!("{err:#}").contains(key), "{err:#}");
        }
    }

    #[test]
    fn the_runners_of_every_enabled_pool_are_counted() {
        let c = Config::parse(
            "[[repo]]\\nrepo=\\"a/b\\"\\nsize=2\\n[[repo]]\\nrepo=\\"a/c\\"\\nsize=3\\n\\
             [[repo]]\\nrepo=\\"a/d\\"\\nsize=9\\nenabled=false\\n",
        )
        .unwrap();
        assert_eq!(c.runner_count(), 5);
    }

    #[test]
    fn template_parses_as_current_format''')

open('src/limits.rs','w').write('''//! What a `strict` runner may use of the machine: CPU, memory, processes, time and disk.

use crate::config::RepoConfig;
use std::time::Duration;

const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;

/// What the engine has, in a podman machine the machine's and not the computer's.
pub struct Host {
    pub cpus: u64,
    pub memory: u64,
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
    pub fn plan(_repo: &RepoConfig, _host: &Host, _runners: usize) -> Self {
        Self {
            memory: 0,
            pids: 0,
            cpus: None,
        }
    }
}

/// Why a runner has to be stopped: its job has run for `busy` (`None`: it has none), or its
/// container has written `written` bytes (`None`: unknown).
pub fn exceeded(
    _job_timeout: Duration,
    _disk: u64,
    _busy: Option<Duration>,
    _written: Option<u64>,
) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(entry: &str) -> RepoConfig {
        crate::config::Config::parse(&format!("[[repo]]\\nrepo = \\"a/b\\"\\n{entry}"))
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
        let set = repo("cpus = 6\\nmemory_mb = 3000\\npids = 200\\n");
        assert_eq!(
            Limits::plan(&set, &HOST, 4),
            Limits {
                memory: 3000 * MIB,
                pids: 200,
                cpus: Some(6),
            }
        );
        // The engine refuses more CPUs than there are.
        assert_eq!(Limits::plan(&repo("cpus = 64\\n"), &HOST, 1).cpus, Some(8));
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
''')

sub('src/main.rs','mod isolation;\n','mod isolation;\nmod limits;\n')
sub('src/main.rs','        cache_up: Default::default(),\n    });','        cache_up: Default::default(),\n        runners: Default::default(),\n        watch: Default::default(),\n    });')
sub('src/daemon.rs','            cache_up: Default::default(),\n        });','            cache_up: Default::default(),\n            runners: Default::default(),\n            watch: Default::default(),\n        });')

f='src/pool.rs'
sub(f,'''    pub cache_up: AtomicBool,
}
''','''    pub cache_up: AtomicBool,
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
''')
sub(f,'use std::sync::atomic::{AtomicBool, Ordering};','use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};')
sub(f,'''            cache_up: Default::default(),
            cfg,''','''            cache_up: Default::default(),
            runners: Arc::new(AtomicUsize::new(4)),
            watch: Watch {
                every: Duration::from_millis(20),
                minute: Duration::from_millis(1),
            },
            cfg,''')
sub(f,'''        ok: bool,
        /// The engine's calls''','''        ok: bool,
        /// Why the run failed.
        why: String,
        /// The engine's calls''')
sub(f,'''            let ok = matches!(pool.run_once(0, &mut rx).await, Ok(Outcome::Job));''','''            let (ok, why) = match pool.run_once(0, &mut rx).await {
                Ok(Outcome::Job) => (true, String::new()),
                Ok(Outcome::Stopped) => (false, "stopped".into()),
                Ok(Outcome::Failed(m)) => (false, m),
                Err(e) => (false, format!("{e:#}")),
            };''')
sub(f,'''                ok,
                calls''','''                ok,
                why,
                calls''')
sub(f,'''    #[test]
    fn nested_containers_gives''','''    /// The stand-in has 8 CPUs and 16 GiB, shared by the 4 runners of `pool_of`.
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
            let probe = job.at("probe", |c| c.contains("memory.max"));
            assert!(job.helper_is_removed_after(probe), "{:#?}", job.calls);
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
    }

    /// The stand-in's `slow` job ends only when it is stopped, and GitHub says it is busy.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_job_that_runs_too_long_is_stopped() {
        let job = OneJob::run("job_timeout_minutes = 100\\n", false, Some("slow")).await;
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
        let job = OneJob::run("isolation = \\"custom\\"\\n", false, Some("no-memory")).await;
        assert!(job.ok, "{}", job.why);
        let runner = job.runner().expect("a runner");
        for flag in ["--memory", "--pids-limit", "--cpus"] {
            assert!(!runner.contains(flag), "{runner}");
        }
    }

    #[test]
    fn nested_containers_gives''')

sub('src/github.rs','''                    if uri.path().contains("/actions/runners") {''','''                    if registers && method == "GET" && uri.path().ends_with("/actions/runners/1") {
                        return axum::Json(json!({
                            "id": 1, "name": "r", "status": "online", "busy": true,
                        }))
                        .into_response();
                    }
                    if uri.path().contains("/actions/runners") {''')

f='tests/fake-engine.sh'
sub(f,'''# and `no-image` says the helper image is not built yet. No network exists beforehand.
''','''# and `no-image` says the helper image is not built yet. No network exists beforehand.
# The engine has 8 CPUs, 16 GiB of memory and 90 GiB free (`disk-full`: 1 GiB). `no-memory`,
# `low-pids`, `cpu-ignored` and `cpu-refused` are limits that do not take effect; `big-disk`
# is a runner that has written 40 GiB, and `slow` or `big-disk` one that runs until stopped.
''')
sub(f,'''case "$*" in
''','''# The value of the `--name=value` argument called $1 among the rest.
value() {
  flag=$1
  shift
  printf '%s\\n' "$@" | sed -n "s/^$flag=\\([0-9]*\\)b*\\$/\\1/p"
}
case "$*" in
info*)
  used=10737418240
  [ ! -e "$d/disk-full" ] || used=106300440576
  echo "8 17179869184 107374182400 $used"
  ;;
*memory.max*)
  memory=$(value --memory "$@")
  pids=$(value --pids-limit "$@")
  cpus=$(value --cpus "$@")
  [ -z "$cpus" ] || [ ! -e "$d/cpu-refused" ] || exit 126
  quota=max
  [ -z "$cpus" ] || [ -e "$d/cpu-ignored" ] || quota=$((cpus * 100000))
  [ ! -e "$d/no-memory" ] || memory=max
  [ ! -e "$d/low-pids" ] || pids=17436
  echo "memory.max ${memory:-max}"
  echo "pids.max ${pids:-max}"
  echo "cpu.max $quota 100000"
  ;;
"start --attach"*)
  if [ -e "$d/slow" ] || [ -e "$d/big-disk" ]; then
    i=0
    while [ ! -e "$d/stopped" ] && [ "$i" -lt 100 ]; do
      sleep 0.05
      i=$((i + 1))
    done
  fi
  ;;
stop*) : >"$d/stopped" ;;
"container inspect --size"*)
  if [ -e "$d/big-disk" ]; then echo 42949672960; else echo 1000; fi
  ;;
''')
