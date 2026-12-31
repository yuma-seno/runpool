//! The job-started hook runpool installs in its runner containers.

/// Where the hook sits inside a runner container.
pub const PATH: &str = "/runpool-job-started.sh";

/// Events whose head can be another repository: the workflow can then run an outsider's code, so
/// the head has to be this repository.
const FROM_A_PULL_REQUEST: &str =
    "pull_request|pull_request_target|pull_request_review|pull_request_review_comment";

/// Only someone with write access, or GitHub on the repository's behalf, can start these.
const STARTED_BY_WRITERS: &str = "push|create|delete|release|deployment|deployment_status|\
     merge_group|schedule|workflow_dispatch|repository_dispatch";

/// Anyone can start these, but the workflow that runs is the default branch's. A workflow that
/// checks out a fork in one of its own steps cannot be told apart here.
const RUNNING_THE_DEFAULT_BRANCH: &str = "issues|issue_comment|discussion|discussion_comment";

/// The hook's text. `guard` stops jobs that run an outsider's code; `cache_marker` is the file
/// whose presence means the pool's cache server is out of the runner's reach.
///
/// The runner does not pass a workflow's `env:` to the hook, and values from the event are only
/// ever compared or printed, never evaluated.
pub fn script(guard: bool, cache_marker: &str) -> String {
    let guard = if guard { guard_script() } else { String::new() };
    format!(
        r#"#!/bin/sh
{guard}if [ -e '{cache_marker}' ]; then
  echo "::warning::runpool: the runner no longer contains ACTIONS_RESULTS_URL, so actions/cache cannot reach the pool cache server"
fi
"#
    )
}

/// Kill the hook's parent, `Runner.Worker`, unless the job is known to be the repository's own.
/// A hook that only fails still lets `if: always()` steps run.
///
/// Every way out that has not decided kills too: the traps cover an unexpected error and the
/// signals of a cancel. Only shell builtins are needed to get there.
fn guard_script() -> String {
    format!(
        r#"stop() {{
  trap - EXIT
  printf '%s\n' "runpool: stopping this job: $1"
  kill -KILL "$PPID"
  exit 1
}}
trap 'stop "the hook could not finish judging the job"' EXIT HUP INT TERM
head_is_ours() {{
  [ -n "${{GITHUB_REPOSITORY:-}}" ] || stop "GITHUB_REPOSITORY is not set"
  [ -n "${{GITHUB_EVENT_PATH:-}}" ] || stop "GITHUB_EVENT_PATH is not set"
  head=$(jq -r "$1 // empty" "$GITHUB_EVENT_PATH") || stop "the event payload could not be read with jq"
  [ -n "$head" ] || stop "the event does not name the head repository"
  [ "$head" = "$GITHUB_REPOSITORY" ] || stop "the head repository is $head, not $GITHUB_REPOSITORY"
}}
case "${{GITHUB_EVENT_NAME:-}}" in
  {FROM_A_PULL_REQUEST}) head_is_ours .pull_request.head.repo.full_name ;;
  workflow_run) head_is_ours .workflow_run.head_repository.full_name ;;
  {STARTED_BY_WRITERS}) ;;
  {RUNNING_THE_DEFAULT_BRANCH}) ;;
  *) stop "the event '${{GITHUB_EVENT_NAME:-}}' is not one runpool lets through" ;;
esac
trap - EXIT HUP INT TERM
"#
    )
}

/// Runs the hook the way the runner does: as a child of the process it may have to kill.
#[cfg(all(test, target_os = "linux"))]
pub mod harness {
    use std::os::unix::process::ExitStatusExt;
    use std::path::Path;
    use std::process::Stdio;

    /// How the runner starts a `.sh` hook, with bash and without it.
    pub const SHELLS: [&[&str]; 2] = [
        &["/bin/bash", "--noprofile", "--norc", "-e", "-o", "pipefail"],
        &["/bin/sh", "-e"],
    ];

    #[derive(Debug)]
    pub struct Run {
        /// The stand-in for `Runner.Worker` was ended by SIGKILL.
        pub worker_killed: bool,
        /// It lived on and saw the hook succeed.
        pub passed: bool,
        pub log: String,
    }

    pub fn run(shell: &[&str], hook: &Path, env: &[(&str, &str)]) -> Run {
        let out = crate::proc::command("/bin/sh")
            .args(["-c", r#""$@" && echo worker-saw-success; :"#, "worker"])
            .args(shell)
            .arg(hook)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .envs(env.iter().copied())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&out.stdout).into_owned()
            + &String::from_utf8_lossy(&out.stderr);
        Run {
            worker_killed: out.status.signal() == Some(9),
            passed: log.contains("worker-saw-success"),
            log,
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::harness::{run, Run, SHELLS};
    use super::*;
    use serde_json::{json, Value};

    const REPO: &str = "me/app";

    /// A hook on disk, with the event payload the runner would hand it.
    struct Job {
        dir: tempfile::TempDir,
    }

    impl Job {
        fn new(guard: bool) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let marker = dir.path().join("unredirected");
            std::fs::write(
                dir.path().join("hook.sh"),
                script(guard, marker.to_str().unwrap()),
            )
            .unwrap();
            Self { dir }
        }

        fn path(&self, name: &str) -> String {
            self.dir.path().join(name).to_str().unwrap().to_string()
        }

        /// One result per shell the runner may use. `over` replaces or removes (`None`) a
        /// variable the runner sets.
        fn run_with(&self, event: &str, payload: &str, over: &[(&str, Option<&str>)]) -> Vec<Run> {
            std::fs::write(self.path("event.json"), payload).unwrap();
            let event_path = self.path("event.json");
            let mut env = vec![
                ("GITHUB_EVENT_NAME", event),
                ("GITHUB_EVENT_PATH", event_path.as_str()),
                ("GITHUB_REPOSITORY", REPO),
            ];
            for (key, value) in over {
                env.retain(|(k, _)| k != key);
                env.extend(value.map(|v| (*key, v)));
            }
            SHELLS
                .iter()
                .map(|s| run(s, &self.dir.path().join("hook.sh"), &env))
                .collect()
        }

        fn run(&self, event: &str, payload: &Value) -> Vec<Run> {
            self.run_with(event, &payload.to_string(), &[])
        }
    }

    #[track_caller]
    fn assert_passes(runs: Vec<Run>, what: &str) {
        for r in runs {
            assert!(r.passed && !r.worker_killed, "{what}: {r:?}");
        }
    }

    /// Stopped means the worker is killed, after the log says why.
    #[track_caller]
    fn assert_stops(runs: Vec<Run>, what: &str) {
        for r in runs {
            assert!(r.worker_killed && !r.passed, "{what}: {r:?}");
            assert!(r.log.contains("runpool:"), "{what}: no reason in {r:?}");
        }
    }

    const PR_EVENTS: [&str; 4] = [
        "pull_request",
        "pull_request_target",
        "pull_request_review",
        "pull_request_review_comment",
    ];

    fn pr_from(head: Value) -> Value {
        json!({"pull_request": {"head": {"repo": head}}})
    }

    fn workflow_run_from(head: Value) -> Value {
        json!({"workflow_run": {"head_repository": head}})
    }

    #[test]
    fn pull_requests_pass_only_from_this_repository() {
        let job = Job::new(true);
        for event in PR_EVENTS {
            let own = pr_from(json!({"full_name": REPO}));
            assert_passes(job.run(event, &own), event);
            let fork = pr_from(json!({"full_name": "outsider/app"}));
            assert_stops(job.run(event, &fork), event);
        }
    }

    #[test]
    fn workflow_run_passes_only_from_this_repository() {
        let job = Job::new(true);
        let own = workflow_run_from(json!({"full_name": REPO}));
        assert_passes(job.run("workflow_run", &own), "own");
        let fork = workflow_run_from(json!({"full_name": "outsider/app"}));
        assert_stops(job.run("workflow_run", &fork), "fork");
    }

    #[test]
    fn events_that_carry_no_outside_ref_pass() {
        let job = Job::new(true);
        for event in [
            "push",
            "create",
            "delete",
            "release",
            "deployment",
            "deployment_status",
            "merge_group",
            "schedule",
            "workflow_dispatch",
            "repository_dispatch",
            "issues",
            "issue_comment",
            "discussion",
            "discussion_comment",
        ] {
            assert_passes(job.run(event, &json!({})), event);
        }
    }

    #[test]
    fn an_event_that_is_not_listed_is_stopped() {
        let job = Job::new(true);
        for event in ["dynamic", "pull_request_new_kind", "Push", "push ", "*", ""] {
            assert_stops(job.run(event, &json!({})), event);
        }
    }

    #[test]
    fn missing_information_stops_the_job() {
        let job = Job::new(true);
        for head in [json!(null), json!({}), json!({"full_name": ""})] {
            assert_stops(job.run("pull_request", &pr_from(head.clone())), "pr");
            assert_stops(
                job.run("workflow_run", &workflow_run_from(head)),
                "workflow_run",
            );
        }
        let own = pr_from(json!({"full_name": REPO})).to_string();
        let gone = job.path("no-such-file");
        for over in [
            ("GITHUB_EVENT_NAME", None),
            ("GITHUB_EVENT_PATH", None),
            ("GITHUB_EVENT_PATH", Some(gone.as_str())),
            ("GITHUB_REPOSITORY", None),
        ] {
            assert_stops(job.run_with("pull_request", &own, &[over]), over.0);
        }
        // Nothing to compare on either side must not count as a match.
        let empty = pr_from(json!({"full_name": ""})).to_string();
        let runs = job.run_with("pull_request", &empty, &[("GITHUB_REPOSITORY", Some(""))]);
        assert_stops(runs, "both empty");
    }

    #[test]
    fn a_hook_that_cannot_judge_still_stops_the_job() {
        let job = Job::new(true);
        let own = pr_from(json!({"full_name": REPO})).to_string();
        for broken in ["", "{", "not json"] {
            assert_stops(job.run_with("pull_request", broken, &[]), broken);
        }
        // No tools at all: neither the JSON reader nor anything else is found.
        let nowhere = job.path("empty");
        let runs = job.run_with("pull_request", &own, &[("PATH", Some(nowhere.as_str()))]);
        assert_stops(runs, "no tools");
    }

    #[test]
    fn a_cancel_while_judging_does_not_let_the_job_through() {
        use std::os::unix::fs::symlink;
        let job = Job::new(true);
        let bin = job.dir.path().join("bin");
        std::fs::create_dir(&bin).unwrap();
        // A JSON reader that signals the hook as the runner does on cancel, then fails. It is a
        // symlink to the shell reading a script, so that no file is executed while written.
        std::fs::write(
            job.dir.path().join("signal"),
            "kill -INT $PPID; kill -TERM $PPID; exit 1\n",
        )
        .unwrap();
        symlink("/bin/sh", bin.join("interpreter")).unwrap();
        let fake = format!(
            "#!{} {}\n",
            bin.join("interpreter").display(),
            job.path("signal")
        );
        std::fs::write(bin.join("jq"), fake).unwrap();
        let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(bin.join("jq"), mode).unwrap();
        let path = format!("{}:/usr/bin:/bin", bin.display());
        let own = pr_from(json!({"full_name": REPO})).to_string();
        let runs = job.run_with("pull_request", &own, &[("PATH", Some(path.as_str()))]);
        assert_stops(runs, "signalled");
    }

    #[test]
    fn values_from_outside_are_never_evaluated() {
        let job = Job::new(true);
        let trap = job.path("evaluated");
        let evil = format!("$(touch {trap})`touch {trap}`");
        let payload = json!({"pull_request": {"head": {
            "ref": evil, "label": evil, "repo": {"full_name": evil},
        }}});
        assert_stops(job.run("pull_request", &payload), "evil name");
        assert_stops(job.run(&evil, &json!({})), "evil event");
        assert!(!std::path::Path::new(&trap).exists());
    }

    #[test]
    fn the_cache_warning_is_part_of_the_hook() {
        for guard in [true, false] {
            let job = Job::new(guard);
            for r in job.run("push", &json!({})) {
                assert!(r.passed && !r.log.contains("::warning::"), "{r:?}");
            }
            std::fs::write(job.path("unredirected"), "").unwrap();
            for r in job.run("push", &json!({})) {
                assert!(r.passed && r.log.contains("::warning::"), "{r:?}");
            }
        }
    }

    #[test]
    fn without_the_guard_the_hook_lets_a_fork_through() {
        let job = Job::new(false);
        let fork = pr_from(json!({"full_name": "outsider/app"}));
        assert_passes(job.run("pull_request", &fork), "custom");
    }
}
