//! TOML configuration.

use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};

pub const DEFAULT_IMAGE: &str = "myoung34/github-runner:ubuntu-noble";

pub const TEMPLATE: &str = r#"# runpool configuration
[github]
# Exactly one of `repo` ("owner/name") or `org`.
repo = "OWNER/REPO"
# org = "my-org"
# Name of the environment variable holding a Fine-grained PAT
# (repo: Administration read/write, or org: Self-hosted runners read/write).
# The token stays on the host and is never passed to containers.
token_env = "GITHUB_TOKEN"
# api_url = "https://api.github.com"

[pool]
# Number of runner containers kept alive at all times.
size = 4
labels = ["self-hosted", "linux", "runpool"]
runner_group_id = 1
name_prefix = "runpool"

[container]
# "docker", "podman" or "auto" (docker first, then podman).
engine = "auto"
image = "myoung34/github-runner:ubuntu-noble"
# If set, `runpool up` builds this Dockerfile first and uses the result
# instead of `image`. Relative paths are resolved from this file's directory.
# dockerfile = "examples/Dockerfile"
# build_context = "examples"
# The default image's entrypoint cannot start from a JIT config, so runpool adds
# `--user runner --entrypoint /actions-runner/run.sh` for it automatically (a
# `--user`/`--entrypoint` given here wins). Custom images must start `run.sh`
# themselves with ACTIONS_RUNNER_INPUT_JITCONFIG set.
extra_args = []
# Optional command override (default: the image's own entrypoint).
# command = ["./run.sh"]
# Name of the env var that receives the JIT config inside the container.
jit_env = "ACTIONS_RUNNER_INPUT_JITCONFIG"

[backoff]
min_secs = 2
max_secs = 300

# state_file = "runpool.state.json"
"#;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub github: Github,
    #[serde(default)]
    pub pool: Pool,
    #[serde(default)]
    pub container: Container,
    #[serde(default)]
    pub backoff: Backoff,
    pub state_file: Option<PathBuf>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Github {
    pub repo: Option<String>,
    pub org: Option<String>,
    #[serde(default = "default_token_env")]
    pub token_env: String,
    #[serde(default = "default_api")]
    pub api_url: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pool {
    #[serde(default = "default_size")]
    pub size: usize,
    #[serde(default = "default_labels")]
    pub labels: Vec<String>,
    #[serde(default = "default_group")]
    pub runner_group_id: u64,
    #[serde(default = "default_prefix")]
    pub name_prefix: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Container {
    #[serde(default = "default_engine")]
    pub engine: String,
    #[serde(default = "default_image")]
    pub image: String,
    pub dockerfile: Option<PathBuf>,
    pub build_context: Option<PathBuf>,
    #[serde(default)]
    pub extra_args: Vec<String>,
    pub command: Option<Vec<String>>,
    #[serde(default = "default_jit_env")]
    pub jit_env: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Backoff {
    #[serde(default = "default_min")]
    pub min_secs: u64,
    #[serde(default = "default_max")]
    pub max_secs: u64,
}

fn default_token_env() -> String {
    "GITHUB_TOKEN".into()
}
fn default_api() -> String {
    "https://api.github.com".into()
}
fn default_size() -> usize {
    4
}
fn default_labels() -> Vec<String> {
    vec!["self-hosted".into(), "linux".into(), "runpool".into()]
}
fn default_group() -> u64 {
    1
}
fn default_prefix() -> String {
    "runpool".into()
}
fn default_engine() -> String {
    "auto".into()
}
fn default_image() -> String {
    DEFAULT_IMAGE.into()
}
fn default_jit_env() -> String {
    "ACTIONS_RUNNER_INPUT_JITCONFIG".into()
}
fn default_min() -> u64 {
    2
}
fn default_max() -> u64 {
    300
}

impl Default for Pool {
    fn default() -> Self {
        Self {
            size: default_size(),
            labels: default_labels(),
            runner_group_id: default_group(),
            name_prefix: default_prefix(),
        }
    }
}
impl Default for Container {
    fn default() -> Self {
        Self {
            engine: default_engine(),
            image: default_image(),
            dockerfile: None,
            build_context: None,
            extra_args: vec![],
            command: None,
            jit_env: default_jit_env(),
        }
    }
}
impl Default for Backoff {
    fn default() -> Self {
        Self {
            min_secs: default_min(),
            max_secs: default_max(),
        }
    }
}

/// Scope of the runner registration endpoints.
impl Github {
    /// `repos/{owner}/{repo}` or `orgs/{org}`.
    pub fn scope(&self) -> Result<String> {
        match (&self.repo, &self.org) {
            (Some(r), None) => Ok(format!("repos/{r}")),
            (None, Some(o)) => Ok(format!("orgs/{o}")),
            _ => bail!("[github]: set exactly one of `repo` or `org`"),
        }
    }
}

impl Config {
    pub fn parse(text: &str) -> Result<Self> {
        let cfg: Config = toml::from_str(text).context("invalid TOML configuration")?;
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path).with_context(|| {
            format!(
                "cannot read config {} (run `runpool init`?)",
                path.display()
            )
        })?;
        let mut cfg = Self::parse(&text)?;
        let base = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        for p in [
            &mut cfg.container.dockerfile,
            &mut cfg.container.build_context,
            &mut cfg.state_file,
        ]
        .into_iter()
        .flatten()
        {
            if p.is_relative() {
                *p = base.join(&*p);
            }
        }
        if cfg.state_file.is_none() {
            cfg.state_file = Some(base.join("runpool.state.json"));
        }
        Ok(cfg)
    }

    pub fn validate(&self) -> Result<()> {
        let scope = self.github.scope()?;
        if let Some(r) = &self.github.repo {
            let ok = r.split('/').count() == 2 && r.split('/').all(|s| !s.is_empty());
            if !ok {
                bail!("[github].repo must look like \"owner/name\" (got {r:?})");
            }
        }
        let _ = scope;
        if self.pool.size == 0 {
            bail!("[pool].size must be at least 1");
        }
        if self.pool.labels.is_empty() {
            bail!("[pool].labels must not be empty");
        }
        if !matches!(self.container.engine.as_str(), "auto" | "docker" | "podman") {
            bail!("[container].engine must be \"auto\", \"docker\" or \"podman\"");
        }
        if self.backoff.min_secs == 0 || self.backoff.max_secs < self.backoff.min_secs {
            bail!("[backoff]: need 0 < min_secs <= max_secs");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_parses() {
        let cfg = Config::parse(TEMPLATE).unwrap();
        assert_eq!(cfg.pool.size, 4);
        assert_eq!(cfg.github.scope().unwrap(), "repos/OWNER/REPO");
        assert_eq!(cfg.container.image, DEFAULT_IMAGE);
    }

    #[test]
    fn minimal_uses_defaults() {
        let cfg = Config::parse("[github]\norg = \"acme\"\n").unwrap();
        assert_eq!(cfg.github.scope().unwrap(), "orgs/acme");
        assert_eq!(cfg.github.token_env, "GITHUB_TOKEN");
        assert!(cfg.container.dockerfile.is_none());
    }

    #[test]
    fn rejects_bad_values() {
        assert!(Config::parse("[github]\n").is_err());
        assert!(Config::parse("[github]\nrepo=\"a\"\n").is_err());
        assert!(Config::parse("[github]\nrepo=\"a/b\"\norg=\"c\"\n").is_err());
        assert!(Config::parse("[github]\nrepo=\"a/b\"\n[pool]\nsize=0\n").is_err());
        assert!(Config::parse("[github]\nrepo=\"a/b\"\n[container]\nengine=\"lxc\"\n").is_err());
        assert!(
            Config::parse("[github]\nrepo=\"a/b\"\n[backoff]\nmin_secs=9\nmax_secs=3\n").is_err()
        );
        assert!(Config::parse("[github]\nrepo=\"a/b\"\nbogus=1\n").is_err());
    }

    #[test]
    fn dockerfile_parses() {
        let cfg =
            Config::parse("[github]\nrepo=\"a/b\"\n[container]\ndockerfile=\"x/Dockerfile\"\n")
                .unwrap();
        assert_eq!(
            cfg.container.dockerfile.unwrap(),
            PathBuf::from("x/Dockerfile")
        );
    }
}
