//! Docker / Podman wrapper (shells out to the CLI so both work unchanged).

use anyhow::{bail, Context, Result};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::process::Stdio;
use tokio::process::Child;

use crate::proc::tokio_command;

/// Container label carrying the id of the pool that started it.
pub const POOL_LABEL: &str = "runpool.pool";

#[derive(Debug, Clone)]
pub struct Engine {
    bin: String,
}

impl Engine {
    /// Resolve `auto` / `docker` / `podman` to a working binary.
    pub async fn detect(pref: &str) -> Result<Self> {
        let candidates: Vec<&str> = match pref {
            "docker" => vec!["docker"],
            "podman" => vec!["podman"],
            _ => vec!["docker", "podman"],
        };
        let mut failures = Vec::new();
        for c in &candidates {
            match tokio_command(c).arg("--version").status().await {
                Ok(s) if s.success() => {
                    return Ok(Self {
                        bin: (*c).to_string(),
                    })
                }
                Ok(s) => failures.push(format!("`{c} --version` exited with {s}")),
                Err(e) => failures.push(format!("`{c}`: {e}")),
            }
        }
        bail!(
            "no container engine found (tried: {}): {}",
            candidates.join(", "),
            failures.join("; ")
        )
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

    #[allow(clippy::too_many_arguments)]
    pub fn spawn_runner(
        &self,
        name: &str,
        pool: &str,
        image: &str,
        jit_env: &str,
        jit: &str,
        extra: &[String],
        command: Option<&[String]>,
    ) -> Result<Child> {
        tokio_command(&self.bin)
            .args(Self::run_args(name, pool, image, jit_env, extra, command))
            .env(jit_env, jit)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .with_context(|| format!("failed to spawn `{} run`", self.bin))
    }

    pub async fn stop(&self, name: &str) {
        let _ = tokio_command(&self.bin)
            .args(["stop", "-t", "10", name])
            .status()
            .await;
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
        let _ = tokio_command(&self.bin)
            .arg("rm")
            .arg("-f")
            .args(&ids)
            .status()
            .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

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
