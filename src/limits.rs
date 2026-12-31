//! What a `strict` runner may use of the machine: CPU, memory, processes, time and disk.

// Until the implementation calls these.
#![allow(dead_code)]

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
