def sub(p, a, b):
    s=open(p).read(); assert s.count(a)==1,(p,a,s.count(a)); open(p,'w').write(s.replace(a,b))

p='src/hook.rs'
s=open(p).read()
start=s.index('// Unused until')
end=s.index('/// Runs the hook the way the runner does')
new=r'''/// Where the hook sits inside a runner container.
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

'''
s=s[:s.index('/// Where the hook sits')]+new+s[end:]
open(p,'w').write(s)

p='src/cache.rs'
sub(p,'const JOB_HOOK_PATH: &str = "/tmp/runpool-job-started.sh";\n','''/// Created by the start script when the job-started hook has to warn that the cache is out of
/// reach.
pub const UNREDIRECTED_MARKER: &str = "/tmp/runpool-cache-unredirected";
''')
sub(p,'''/// the alias, prints how many it replaced (`REPORT_PREFIX`), and when that is 0 points the
/// runner's job-started hook at `hook` so the job log carries a warning. Nothing here knows a''','''/// the alias, prints how many it replaced (`REPORT_PREFIX`), and when that is 0 creates `marker`
/// and points the runner at the job-started hook, which then warns in the job log. Nothing here knows a''')
sub(p,'pub fn start_script(root: &str, hook: &str) -> String {','pub fn start_script(root: &str, marker: &str) -> String {\n    let hook = crate::hook::PATH;')
sub(p,'''  printf '%s\\n' '#!/bin/sh' 'echo "::warning::runpool: the runner no longer contains {RESULTS_URL_VAR}, so actions/cache cannot reach the pool cache server"' > '{hook}'
  chmod +x '{hook}'
''','''  touch '{marker}'
''')
sub(p,'start_script(RUNNER_ROOT, JOB_HOOK_PATH),','start_script(RUNNER_ROOT, UNREDIRECTED_MARKER),')

p='src/pool.rs'
sub(p,'''    /// `run` arguments and command of a runner: with a running cache server it joins the shared
    /// network and starts through the script that points it at the server.
    fn runner_args(&self) -> (Vec<String>, Option<Vec<String>>) {''','''    /// `run` arguments, command and job-started hook of a runner: with a running cache server it
    /// joins the shared network and starts through the script that points it at the server.
    fn runner_args(&self) -> (Vec<String>, Option<Vec<String>>, Option<String>) {''')
sub(p,'''        let Some(cache) = runner_cache(&self.cfg, self.cache_up.load(Ordering::Relaxed)) else {
            return (args, self.cfg.command.clone());
        };''','''        let strict = self.cfg.is_strict();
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
        };''')
sub(p,'        (args, Some(cmd))\n','        (args, Some(cmd), hook)\n')
sub(p,'''        let (run_args, command) = self.runner_args();
        self.engine.spawn_runner(
            name,
            &self.cfg.display_name(),
            &self.image,
            &self.cfg.jit_env,
            jit,
            &run_args,
            command.as_deref(),
        )
''','''        let (run_args, command, hook) = self.runner_args();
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
''')

p='src/engine.rs'
s=open(p).read()
a=s.index('    #[allow(clippy::too_many_arguments)]\n    pub fn spawn_runner(')
b=s.index('    pub async fn stop(&self, name: &str)')
new='''    /// Start a runner container; the child's output is the container's. With `hook`, the
    /// container is created, given the hook file and only then started, so that an image keeps
    /// its own entrypoint. A container that did not get its hook is removed, never started.
    #[allow(clippy::too_many_arguments)]
    pub async fn spawn_runner(
        &self,
        name: &str,
        pool: &str,
        image: &str,
        jit_env: &str,
        jit: &str,
        extra: &[String],
        command: Option<&[String]>,
        hook: Option<&str>,
    ) -> Result<Child> {
        let mut args = Self::run_args(name, pool, image, jit_env, extra, command);
        let Some(hook) = hook else {
            let mut run = tokio_command(&self.bin);
            run.args(args).env(jit_env, jit);
            return self.attached(run);
        };
        // A container's variables are fixed when it is made, so the value goes with this call.
        args[0] = "create".into();
        let mut create = tokio_command(&self.bin);
        create.args(args).env(jit_env, jit);
        self.finish(create, "create").await?;
        let started = async {
            self.copy_hook(name, hook).await?;
            let mut start = tokio_command(&self.bin);
            start.args(["start", "--attach", name]);
            self.attached(start)
        }
        .await;
        if started.is_err() {
            let _ = tokio_command(&self.bin)
                .args(["rm", "-f", name])
                .status()
                .await;
        }
        started
    }

    fn attached(&self, mut cmd: tokio::process::Command) -> Result<Child> {
        cmd.stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .with_context(|| format!("failed to spawn `{}`", self.bin))
    }

    /// Run a command to its end; a failure carries what the engine said.
    async fn finish(&self, mut cmd: tokio::process::Command, what: &str) -> Result<()> {
        let out = cmd
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .output()
            .await
            .with_context(|| format!("failed to run `{} {what}`", self.bin))?;
        if !out.status.success() {
            bail!(
                "`{} {what}` failed ({}): {}",
                self.bin,
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(())
    }

    async fn copy_hook(&self, name: &str, hook: &str) -> Result<()> {
        let mut file = tempfile::NamedTempFile::new()?;
        file.write_all(hook.as_bytes())?;
        // The copy keeps the mode, and the runner is not the file's owner.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.as_file()
                .set_permissions(std::fs::Permissions::from_mode(0o644))?;
        }
        // Closed before the engine reads it: Windows may refuse to share an open file.
        let file = file.into_temp_path();
        let mut cp = tokio_command(&self.bin);
        cp.arg("cp")
            .arg(&file)
            .arg(format!("{name}:{}", crate::hook::PATH));
        self.finish(cp, "cp").await
    }

'''
s=s[:a]+new+s[b:]
s=s.replace('use std::hash::{Hash, Hasher};\n','use std::hash::{Hash, Hasher};\nuse std::io::Write;\n')
open(p,'w').write(s)
