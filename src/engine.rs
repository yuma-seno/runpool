//! Docker / Podman wrapper (shells out to the CLI so both work unchanged).

use anyhow::{bail, Context, Result};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::Write;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::Child;

use crate::proc::tokio_command;

/// Container label carrying the id of the pool that started it.
pub const POOL_LABEL: &str = "runpool.pool";

/// Whether `bin` runs at all, and then whether it says it is rootless.
async fn probe(bin: &'static str) -> Result<Option<bool>, String> {
    match tokio_command(bin).arg("--version").status().await {
        Ok(s) if s.success() => Ok(rootless_of(bin).await),
        Ok(s) => Err(format!("`{bin} --version` exited with {s}")),
        Err(e) => Err(format!("`{bin}`: {e}")),
    }
}

async fn rootless_of(bin: &str) -> Option<bool> {
    let format = match bin {
        "podman" => "{{.Host.Security.Rootless}}",
        _ => "{{.SecurityOptions}}",
    };
    let mut cmd = tokio_command(bin);
    cmd.args(["info", "--format", format]).kill_on_drop(true);
    let out = tokio::time::timeout(Duration::from_secs(30), cmd.output())
        .await
        .ok()?
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let said = String::from_utf8_lossy(&out.stdout);
    match bin {
        "podman" => said.trim().parse().ok(),
        _ => Some(said.contains("name=rootless")),
    }
}

#[derive(Debug, Clone)]
pub struct Engine {
    bin: String,
    /// What the engine said about itself; `None` when it did not answer.
    rootless: Option<bool>,
}

impl Engine {
    /// Resolve `auto` / `docker` / `podman` to a working binary.
    pub async fn detect(pref: &str) -> Result<Self> {
        Self::detect_with(pref, probe).await
    }

    /// `detect` with the question "is this binary there, and is it rootless" handed in.
    /// `auto` takes a rootless Podman first, the only engine a strict repository accepts,
    /// then Docker, then whatever Podman there is.
    pub async fn detect_with<F, Fut>(pref: &str, probe: F) -> Result<Self>
    where
        F: Fn(&'static str) -> Fut,
        Fut: std::future::Future<Output = Result<Option<bool>, String>>,
    {
        let candidates: &[&'static str] = match pref {
            "docker" => &["docker"],
            "podman" => &["podman"],
            _ => &["podman", "docker"],
        };
        let mut fallback = None;
        let mut failures = Vec::new();
        for &bin in candidates {
            match probe(bin).await {
                Ok(rootless) => {
                    let found = Self {
                        bin: bin.into(),
                        rootless,
                    };
                    if pref == "auto" && bin == "podman" && rootless != Some(true) {
                        fallback = Some(found);
                    } else {
                        return Ok(found);
                    }
                }
                Err(e) => failures.push(e),
            }
        }
        match fallback {
            Some(found) => Ok(found),
            None => bail!(
                "no container engine found (tried: {}): {}",
                candidates.join(", "),
                failures.join("; ")
            ),
        }
    }

    #[cfg(test)]
    pub fn fake(bin: &str, rootless: Option<bool>) -> Self {
        Self {
            bin: bin.into(),
            rootless,
        }
    }

    /// Run one engine command and collect its output, whatever its exit status.
    pub async fn output(&self, args: &[&str]) -> Result<std::process::Output> {
        Ok(tokio_command(&self.bin)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await?)
    }

    /// Run one engine command, feeding it `input`; its stdout, or an error with its stderr.
    pub async fn stdout(&self, args: &[&str], input: Option<&str>) -> Result<String> {
        let mut cmd = tokio_command(&self.bin);
        cmd.args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        if input.is_some() {
            cmd.stdin(Stdio::piped());
        }
        let what = || format!("`{} {}`", self.bin, args.join(" "));
        let mut child = cmd.spawn().with_context(what)?;
        if let (Some(mut stdin), Some(input)) = (child.stdin.take(), input) {
            // A command that exits without reading says why in its status and stderr.
            let _ = stdin.write_all(input.as_bytes()).await;
        }
        let out = child.wait_with_output().await.with_context(what)?;
        if !out.status.success() {
            bail!(
                "{} failed ({}): {}",
                what(),
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    pub fn rootless(&self) -> Option<bool> {
        self.rootless
    }

    pub fn bin(&self) -> &str {
        &self.bin
    }

    /// Tag derived from the Dockerfile's path and content, so edits trigger a rebuild
    /// and unchanged files hit the engine's layer cache.
    pub fn local_tag(dockerfile: &Path) -> Result<String> {
        let content = std::fs::read(dockerfile)
            .with_context(|| format!("cannot read Dockerfile {}", dockerfile.display()))?;
        let mut h = DefaultHasher::new();
        dockerfile.hash(&mut h);
        content.hash(&mut h);
        Ok(format!("runpool-local:{:016x}", h.finish()))
    }

    pub fn build_args(tag: &str, dockerfile: &Path, context: &Path) -> Vec<String> {
        vec![
            "build".into(),
            "-t".into(),
            tag.into(),
            "-f".into(),
            dockerfile.to_string_lossy().into_owned(),
            context.to_string_lossy().into_owned(),
        ]
    }

    /// Build the user's Dockerfile and return the resulting image tag.
    pub async fn build(&self, dockerfile: &Path, context: Option<&Path>) -> Result<String> {
        let tag = Self::local_tag(dockerfile)?;
        let default_ctx = dockerfile
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let ctx = context.unwrap_or(default_ctx);
        tracing::info!(%tag, dockerfile = %dockerfile.display(), "building runner image");
        // Output is captured, not inherited: a resident process has no console to print to.
        let out = tokio_command(&self.bin)
            .args(Self::build_args(&tag, dockerfile, ctx))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .with_context(|| format!("failed to run `{} build`", self.bin))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let tail: Vec<&str> = err.lines().rev().take(10).collect();
            let tail: Vec<&str> = tail.into_iter().rev().collect();
            bail!(
                "`{} build` failed ({}): {}",
                self.bin,
                out.status,
                tail.join("\n")
            );
        }
        Ok(tag)
    }

    /// Arguments for `run`. The JIT config is passed as `-e NAME` (value taken from the
    /// client's environment) so it never shows up in the process list.
    pub fn run_args(
        name: &str,
        pool: &str,
        image: &str,
        jit_env: &str,
        extra: &[String],
        command: Option<&[String]>,
    ) -> Vec<String> {
        let mut a: Vec<String> = vec![
            "run".into(),
            "--rm".into(),
            "--name".into(),
            name.into(),
            "--label".into(),
            format!("{POOL_LABEL}={pool}"),
            "-e".into(),
            jit_env.into(),
        ];
        a.extend(extra.iter().cloned());
        a.push(image.into());
        if let Some(c) = command {
            a.extend(c.iter().cloned());
        }
        a
    }

    /// Start a runner container; the child's output is the container's. With `hook`, the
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

    pub async fn stop(&self, name: &str) {
        if let Err(e) = self.stdout(&["stop", "-t", "10", name], None).await {
            tracing::warn!(container = %name, error = %e, "could not stop the container");
        }
    }

    /// `ps` arguments selecting one pool's containers. The label is what scopes it: two
    /// pools (e.g. two repos) may share a name prefix, so the name alone would also match
    /// the other pool's running containers.
    pub fn list_args(prefix: &str, pool: &str) -> Vec<String> {
        vec![
            "ps".into(),
            "-aq".into(),
            "--filter".into(),
            format!("name={prefix}"),
            "--filter".into(),
            format!("label={POOL_LABEL}={pool}"),
        ]
    }

    /// Force-remove leftover containers of `pool` whose name starts with `prefix`.
    pub async fn remove_by_prefix(&self, prefix: &str, pool: &str) {
        let out = tokio_command(&self.bin)
            .args(Self::list_args(prefix, pool))
            .stdout(Stdio::piped())
            .output()
            .await;
        let Ok(out) = out else { return };
        let ids: Vec<String> = String::from_utf8_lossy(&out.stdout)
            .split_whitespace()
            .map(str::to_string)
            .collect();
        if ids.is_empty() {
            return;
        }
        tracing::info!(count = ids.len(), "removing leftover containers");
        // A runner depends on its helper's namespaces, and Podman then removes the helper only
        // together with it (`--depend`), after which the runner's own id is gone (`--ignore`).
        let depend: &[&str] = match self.bin.as_str() {
            "podman" => &["--depend", "--ignore"],
            _ => &[],
        };
        let _ = tokio_command(&self.bin)
            .arg("rm")
            .arg("-f")
            .args(depend)
            .args(&ids)
            .status()
            .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// What `detect` picks when each installed binary answers as listed; the rest are absent.
    async fn pick(pref: &str, installed: &[(&str, Option<bool>)]) -> (String, Option<bool>) {
        let e = Engine::detect_with(pref, |bin| {
            let found = installed.iter().find(|(b, _)| *b == bin).map(|(_, r)| *r);
            async move { found.ok_or_else(|| "not found".to_string()) }
        })
        .await
        .unwrap();
        (e.bin().to_string(), e.rootless())
    }

    #[tokio::test]
    async fn auto_takes_rootless_podman_first() {
        let both = [("docker", Some(false)), ("podman", Some(true))];
        assert_eq!(pick("auto", &both).await, ("podman".into(), Some(true)));
    }

    #[tokio::test]
    async fn auto_prefers_docker_to_a_podman_that_is_not_rootless() {
        for podman in [Some(false), None] {
            let both = [("docker", Some(false)), ("podman", podman)];
            assert_eq!(pick("auto", &both).await.0, "docker");
            assert_eq!(pick("auto", &both[1..]).await, ("podman".into(), podman));
        }
    }

    #[tokio::test]
    async fn a_named_engine_is_used_as_is() {
        let both = [("docker", Some(false)), ("podman", Some(true))];
        assert_eq!(pick("docker", &both).await.0, "docker");
        assert_eq!(pick("podman", &both).await.0, "podman");
        assert!(
            Engine::detect_with("podman", |_| async { Err("not found".to_string()) })
                .await
                .is_err()
        );
    }

    #[test]
    fn run_args_never_contain_secret_value() {
        let a = Engine::run_args(
            "n1",
            "a/b",
            "img:1",
            "ACTIONS_RUNNER_INPUT_JITCONFIG",
            &["--cpus=2".into()],
            None,
        );
        assert_eq!(
            a,
            [
                "run",
                "--rm",
                "--name",
                "n1",
                "--label",
                "runpool.pool=a/b",
                "-e",
                "ACTIONS_RUNNER_INPUT_JITCONFIG",
                "--cpus=2",
                "img:1"
            ]
        );
    }

    #[test]
    fn same_prefix_different_pools_select_different_containers() {
        let a = Engine::list_args("runpool-h-", "o/a");
        let b = Engine::list_args("runpool-h-", "o/b");
        assert_ne!(a, b);
        assert!(a.contains(&"label=runpool.pool=o/a".to_string()));
        assert!(!a.iter().any(|x| x.contains("o/b")));
    }

    #[test]
    fn run_args_with_command() {
        let a = Engine::run_args("n", "p", "i", "E", &[], Some(&["./run.sh".to_string()]));
        assert_eq!(a.last().unwrap(), "./run.sh");
    }

    #[test]
    fn build_args_shape() {
        let a = Engine::build_args("t:1", &PathBuf::from("d/Dockerfile"), &PathBuf::from("d"));
        assert_eq!(a, ["build", "-t", "t:1", "-f", "d/Dockerfile", "d"]);
    }

    #[test]
    fn local_tag_changes_with_content() {
        let dir = std::env::temp_dir().join(format!("runpool-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("Dockerfile");
        std::fs::write(&f, "FROM scratch\n").unwrap();
        let t1 = Engine::local_tag(&f).unwrap();
        assert_eq!(t1, Engine::local_tag(&f).unwrap());
        std::fs::write(&f, "FROM scratch\nRUN true\n").unwrap();
        assert_ne!(t1, Engine::local_tag(&f).unwrap());
        assert!(t1.starts_with("runpool-local:"));
        std::fs::remove_dir_all(dir).ok();
    }
}
