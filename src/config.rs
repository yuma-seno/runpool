//! TOML configuration.

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const DEFAULT_IMAGE: &str = "myoung34/github-runner:ubuntu-noble";

pub const TEMPLATE: &str = r#"# runpool configuration
# "docker", "podman" or "auto" (rootless Podman first, then Docker, then any Podman).
engine = "auto"
# state_file = "runpool.state.json"

[backoff]
min_secs = 2
max_secs = 300

# One [[repo]] table per pool. Add more tables to serve more repositories.
[[repo]]
# Exactly one of `repo` ("owner/name") or `org`.
repo = "OWNER/REPO"
# org = "my-org"
# enabled = true
# Name of the environment variable holding a Fine-grained PAT
# (repo: Administration read/write, or org: Self-hosted runners read/write).
# The token stays on the host and is never passed to containers.
token_env = "GITHUB_TOKEN"
# api_url = "https://api.github.com"
# Number of runner containers kept alive at all times.
size = 4
labels = ["self-hosted", "linux", "runpool"]
runner_group_id = 1
name_prefix = "runpool"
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
# "strict" (the default) accepts only a rootless Podman and no extra_args. "custom" lifts
# both limits.
# isolation = "strict"
# Extra TCP ports a "strict" runner may reach on public IPv4 addresses, in addition to
# 80 and 443 (for example an external database: [5432]). Ports must be 1-65535; duplicates
# are ignored when the rules are built. Inward ranges, the host and IPv6 stay refused.
# allowed_egress_ports = []
# Limits of each "strict" runner ("custom" has none; see README, "Limits of a strict
# runner"). No runner starts where the memory or process limit does not take effect.
# cpus = 2                   # default: the engine's CPUs / runners of all pools, at least 1
# memory_mb = 4096           # default: the engine's memory less a tenth (at least 1 GiB),
#                            # / runners of all pools, at least 512
# pids = 4096
# job_timeout_minutes = 360
# disk_gb = 30               # written by one runner's container before it is stopped
# min_free_disk_gb = 10      # free space needed to start a runner; 0 does not check
# Lets jobs run containers inside the runner (see README, "Containers inside jobs").
# With extra_args, a rootful engine or this, the repository has to be private.
# nested_containers = false
# Optional command override (default: the image's own entrypoint).
# command = ["./run.sh"]
# Name of the env var that receives the JIT config inside the container.
jit_env = "ACTIONS_RUNNER_INPUT_JITCONFIG"

# Run an Actions cache server beside this pool, on a network shared with its runners.
# Nothing starts unless `image` is set.
# [repo.cache]
# image = "<cache server image>"
# dir = "cache/owner-name"   # default: cache/<repo> under the state directory
# port = 3000
# max_size_gb = 10
# cleanup_days = 7           # remove entries unused this long; 0 keeps them
"#;

/// How far a repository's runners are walled off from this machine.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Isolation {
    #[default]
    Strict,
    Custom,
}

/// One pool: the runners kept alive for a single repository (or organisation).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RepoConfig {
    /// `owner/name`. Exactly one of `repo` / `org` must be set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub org: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_image")]
    pub image: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dockerfile: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_context: Option<PathBuf>,
    #[serde(default = "default_size")]
    pub size: usize,
    #[serde(default = "default_labels")]
    pub labels: Vec<String>,
    #[serde(default)]
    pub extra_args: Vec<String>,
    #[serde(default)]
    pub isolation: Isolation,
    /// Jobs of this repository run containers inside the runner.
    #[serde(default)]
    pub nested_containers: bool,
    /// Extra TCP ports a `strict` runner may reach on public IPv4 addresses, in addition to
    /// 80 and 443. Duplicates are collapsed when building the rules.
    #[serde(default)]
    pub allowed_egress_ports: Vec<std::num::NonZeroU16>,
    /// The limits below apply to `strict` runners only. Unset: an equal share of the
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
    pub name_prefix: String,
    #[serde(default = "default_group")]
    pub runner_group_id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    #[serde(default = "default_jit_env")]
    pub jit_env: String,
    /// Name of the environment variable holding the PAT; the token itself is never stored.
    #[serde(default = "default_token_env")]
    pub token_env: String,
    #[serde(default = "default_api")]
    pub api_url: String,
    /// Actions cache server run beside this pool; absent means none is started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache: Option<CacheConfig>,
}

/// The cache server container of one pool. runpool hands the limits to the server as its own
/// settings; the server does the cleaning.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CacheConfig {
    /// Server image. Without it no cache container is started, and none is named here on purpose.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Host folder holding the cached data. Default: `cache/<repo>` under runpool's state directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dir: Option<PathBuf>,
    /// Port the server listens on inside the shared network.
    #[serde(default = "default_cache_port")]
    pub port: u16,
    /// Entries are evicted beyond this total size.
    #[serde(default = "default_cache_max_gb")]
    pub max_size_gb: u64,
    /// Entries unused for this many days are removed; 0 keeps them forever.
    #[serde(default = "default_cache_cleanup_days")]
    pub cleanup_days: u64,
}

fn default_pids() -> u64 {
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

fn default_cache_port() -> u16 {
    3000
}
fn default_cache_max_gb() -> u64 {
    10
}
fn default_cache_cleanup_days() -> u64 {
    7
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Backoff {
    #[serde(default = "default_min")]
    pub min_secs: u64,
    #[serde(default = "default_max")]
    pub max_secs: u64,
}

/// Whole configuration: global settings plus one entry per repository.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default = "default_engine")]
    pub engine: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_file: Option<PathBuf>,
    #[serde(default)]
    pub backoff: Backoff,
    #[serde(default, rename = "repo")]
    pub repos: Vec<RepoConfig>,
}

/// The pre-0.2 single-repo layout (`[github]`, `[pool]`, `[container]`, `[backoff]`).
mod legacy {
    use super::*;

    #[derive(Deserialize)]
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

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Github {
        pub repo: Option<String>,
        pub org: Option<String>,
        #[serde(default = "default_token_env")]
        pub token_env: String,
        #[serde(default = "default_api")]
        pub api_url: String,
    }

    #[derive(Deserialize)]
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

    #[derive(Deserialize)]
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
        #[serde(default)]
        pub isolation: super::Isolation,
        #[serde(default)]
        pub nested_containers: bool,
        pub command: Option<Vec<String>>,
        #[serde(default = "default_jit_env")]
        pub jit_env: String,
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
                isolation: Default::default(),
                nested_containers: false,
                command: None,
                jit_env: default_jit_env(),
            }
        }
    }

    impl From<Config> for super::Config {
        fn from(c: Config) -> Self {
            super::Config {
                engine: c.container.engine,
                state_file: c.state_file,
                backoff: c.backoff,
                repos: vec![RepoConfig {
                    repo: c.github.repo,
                    org: c.github.org,
                    enabled: true,
                    image: c.container.image,
                    dockerfile: c.container.dockerfile,
                    build_context: c.container.build_context,
                    size: c.pool.size,
                    labels: c.pool.labels,
                    extra_args: c.container.extra_args,
                    isolation: c.container.isolation,
                    nested_containers: c.container.nested_containers,
                    allowed_egress_ports: vec![],
                    cpus: None,
                    memory_mb: None,
                    pids: default_pids(),
                    job_timeout_minutes: default_job_timeout(),
                    disk_gb: default_disk_gb(),
                    min_free_disk_gb: default_min_free_disk_gb(),
                    name_prefix: c.pool.name_prefix,
                    runner_group_id: c.pool.runner_group_id,
                    command: c.container.command,
                    jit_env: c.container.jit_env,
                    token_env: c.github.token_env,
                    api_url: c.github.api_url,
                    cache: None,
                }],
            }
        }
    }
}

fn default_true() -> bool {
    true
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

impl Default for Backoff {
    fn default() -> Self {
        Self {
            min_secs: default_min(),
            max_secs: default_max(),
        }
    }
}

/// `<user config dir>/runpool/config.toml`: `%APPDATA%\runpool`,
/// `~/Library/Application Support/runpool` or `~/.config/runpool`.
pub fn config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("runpool").join("config.toml"))
}

/// Replace `path` with `text`: temp file in the same directory, then rename.
pub fn write_atomic(path: &Path, text: &str) -> Result<()> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    let mut tmp_name = path
        .file_name()
        .context("config path has no file name")?
        .to_owned();
    tmp_name.push(".tmp");
    let tmp = dir.join(tmp_name);
    std::fs::write(&tmp, text).with_context(|| format!("cannot write {}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        anyhow::Error::new(e).context(format!("cannot replace {}", path.display()))
    })
}

impl RepoConfig {
    /// `repos/{owner}/{repo}` or `orgs/{org}`.
    pub fn scope(&self) -> Result<String> {
        match (&self.repo, &self.org) {
            (Some(r), None) => Ok(format!("repos/{r}")),
            (None, Some(o)) => Ok(format!("orgs/{o}")),
            _ => bail!("set exactly one of `repo` or `org`"),
        }
    }

    /// Whether the strict rules apply. Every caller that treats a repository differently by
    /// isolation asks here.
    pub fn is_strict(&self) -> bool {
        self.isolation == Isolation::Strict
    }

    /// Human-readable identity, used in error messages.
    pub fn display_name(&self) -> String {
        self.repo
            .as_deref()
            .or(self.org.as_deref())
            .unwrap_or("<unnamed>")
            .to_string()
    }

    pub fn validate(&self) -> Result<()> {
        self.scope()?;
        if let Some(r) = &self.repo {
            let ok = r.split('/').count() == 2 && r.split('/').all(|s| !s.is_empty());
            if !ok {
                bail!("repo must look like \"owner/name\" (got {r:?})");
            }
        }
        if let Some(o) = &self.org {
            if o.is_empty() || o.contains('/') {
                bail!("org must be a bare organisation name (got {o:?})");
            }
        }
        if self.size == 0 {
            bail!("size must be at least 1");
        }
        for (key, value) in [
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
        if self.labels.is_empty() {
            bail!("labels must not be empty");
        }
        Ok(())
    }
}

impl Config {
    /// How many runners the enabled pools keep, all of them on the same machine.
    pub fn runner_count(&self) -> usize {
        self.repos
            .iter()
            .filter(|r| r.enabled)
            .fold(0, |n, r| n.saturating_add(r.size))
    }

    /// Parse either the multi-repo layout or a legacy single-repo file.
    pub fn parse(text: &str) -> Result<Self> {
        let table: toml::Table = toml::from_str(text).context("invalid TOML configuration")?;
        let cfg: Config = if table.contains_key("github") {
            table
                .try_into::<legacy::Config>()
                .context("invalid legacy configuration")?
                .into()
        } else {
            table.try_into().context("invalid configuration")?
        };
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
        let paths = cfg
            .repos
            .iter_mut()
            .flat_map(|r| [&mut r.dockerfile, &mut r.build_context])
            .chain([&mut cfg.state_file]);
        for p in paths.flatten() {
            if p.is_relative() {
                *p = base.join(&*p);
            }
        }
        if cfg.state_file.is_none() {
            cfg.state_file = Some(base.join("runpool.state.json"));
        }
        Ok(cfg)
    }

    /// Write the configuration atomically: temp file in the same directory, then rename.
    // Used by the GUI/daemon that edits the file.
    pub fn save(&self, path: &Path) -> Result<()> {
        self.validate()?;
        let text = toml::to_string_pretty(self).context("cannot serialize configuration")?;
        write_atomic(path, &text)
    }

    /// The repo `up` runs: the one named `selected` (`owner/name` or org), else the first enabled.
    pub fn select(&self, selected: Option<&str>) -> Result<&RepoConfig> {
        match selected {
            Some(name) => self
                .repos
                .iter()
                .find(|r| r.repo.as_deref() == Some(name) || r.org.as_deref() == Some(name))
                .with_context(|| format!("no [[repo]] named {name:?} in the configuration")),
            None => self
                .repos
                .iter()
                .find(|r| r.enabled)
                .context("no enabled [[repo]] in the configuration"),
        }
    }

    pub fn validate(&self) -> Result<()> {
        if !matches!(self.engine.as_str(), "auto" | "docker" | "podman") {
            bail!("engine must be \"auto\", \"docker\" or \"podman\"");
        }
        if self.backoff.min_secs == 0 || self.backoff.max_secs < self.backoff.min_secs {
            bail!("[backoff]: need 0 < min_secs <= max_secs");
        }
        let mut seen = std::collections::HashSet::new();
        for (i, r) in self.repos.iter().enumerate() {
            r.validate()
                .with_context(|| format!("[[repo]] #{} ({})", i + 1, r.display_name()))?;
            if !seen.insert(r.scope()?.to_ascii_lowercase()) {
                bail!("duplicate [[repo]] entry for {}", r.display_name());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroU16;

    const MULTI: &str = r#"
engine = "podman"
[backoff]
min_secs = 3
max_secs = 60

[[repo]]
repo = "a/b"
size = 2
labels = ["x"]
name_prefix = "bee"
extra_args = ["--cpus=2"]

[[repo]]
org = "acme"
enabled = false
image = "img:1"
"#;

    fn one(extra: &str) -> String {
        format!("[[repo]]\nrepo=\"a/b\"\n{extra}")
    }

    #[test]
    fn resource_limits_have_defaults_and_can_be_changed() {
        let c = Config::parse(&one("")).unwrap();
        let r = &c.repos[0];
        assert_eq!((r.cpus, r.memory_mb, r.pids), (None, None, 4096));
        assert_eq!(
            (r.job_timeout_minutes, r.disk_gb, r.min_free_disk_gb),
            (360, 30, 10)
        );
        let c = Config::parse(&one("cpus = 3\nmemory_mb = 2048\npids = 100\n")).unwrap();
        let r = &c.repos[0];
        assert_eq!((r.cpus, r.memory_mb, r.pids), (Some(3), Some(2048), 100));
    }

    #[test]
    fn allowed_egress_ports_default_to_empty_and_accept_duplicates() {
        let c = Config::parse(&one("")).unwrap();
        assert!(c.repos[0].allowed_egress_ports.is_empty());

        let c = Config::parse(&one("allowed_egress_ports = [5432, 3306]\n")).unwrap();
        assert_eq!(
            c.repos[0].allowed_egress_ports,
            [5432, 3306].map(|p| NonZeroU16::new(p).unwrap())
        );

        let c = Config::parse(&one("allowed_egress_ports = [443, 5432, 5432]\n")).unwrap();
        assert_eq!(
            c.repos[0].allowed_egress_ports,
            [443, 5432, 5432].map(|p| NonZeroU16::new(p).unwrap())
        );
    }

    #[test]
    fn invalid_allowed_egress_ports_are_refused() {
        for raw in ["[0]", "[65536]", "[-1]", "[\"5432\"]", "[5432.5]"] {
            let text = one(&format!("allowed_egress_ports = {raw}\n"));
            let msg = format!("{:#}", Config::parse(&text).unwrap_err());
            assert!(
                msg.contains("allowed_egress_ports") && !msg.contains("unknown field"),
                "{raw}: {msg}"
            );
        }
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
            let err = Config::parse(&one(&format!("{key} = 0\n"))).unwrap_err();
            assert!(format!("{err:#}").contains(key), "{err:#}");
        }
    }

    #[test]
    fn the_runners_of_every_enabled_pool_are_counted() {
        let c = Config::parse(
            "[[repo]]\nrepo=\"a/b\"\nsize=2\n[[repo]]\nrepo=\"a/c\"\nsize=3\n\
             [[repo]]\nrepo=\"a/d\"\nsize=9\nenabled=false\n",
        )
        .unwrap();
        assert_eq!(c.runner_count(), 5);
    }

    #[test]
    fn template_parses_as_current_format() {
        let table: toml::Table = toml::from_str(TEMPLATE).unwrap();
        assert!(
            !table.contains_key("github"),
            "template uses the legacy layout"
        );
        let cfg = Config::parse(TEMPLATE).unwrap();
        assert_eq!(cfg.repos.len(), 1);
        assert_eq!(cfg.repos[0].size, 4);
        assert_eq!(cfg.repos[0].scope().unwrap(), "repos/OWNER/REPO");
        assert_eq!(cfg.repos[0].image, DEFAULT_IMAGE);
    }

    #[test]
    fn example_config_parses_as_current_format() {
        let text = include_str!("../examples/runpool.toml");
        let table: toml::Table = toml::from_str(text).unwrap();
        assert!(!table.contains_key("github"));
        assert_eq!(Config::parse(text).unwrap().repos.len(), 1);
    }

    #[test]
    fn parses_multi_repo() {
        let cfg = Config::parse(MULTI).unwrap();
        assert_eq!(cfg.engine, "podman");
        assert_eq!(cfg.backoff.max_secs, 60);
        assert_eq!(cfg.repos.len(), 2);
        let a = &cfg.repos[0];
        assert_eq!((a.size, a.name_prefix.as_str()), (2, "bee"));
        assert_eq!(a.labels, ["x"]);
        assert!(a.enabled);
        let b = &cfg.repos[1];
        assert_eq!(b.scope().unwrap(), "orgs/acme");
        assert!(!b.enabled);
        assert_eq!(b.image, "img:1");
        // `select` skips disabled entries unless named.
        assert_eq!(cfg.select(None).unwrap().repo.as_deref(), Some("a/b"));
        assert_eq!(
            cfg.select(Some("acme")).unwrap().org.as_deref(),
            Some("acme")
        );
        assert!(cfg.select(Some("nope")).is_err());
    }

    #[test]
    fn defaults() {
        let cfg = Config::parse(&one("")).unwrap();
        assert_eq!(cfg.engine, "auto");
        assert_eq!(cfg.backoff, Backoff::default());
        let r = &cfg.repos[0];
        assert!(r.enabled);
        assert_eq!(r.size, 4);
        assert_eq!(r.image, DEFAULT_IMAGE);
        assert_eq!(r.labels, default_labels());
        assert_eq!(r.name_prefix, "runpool");
        assert_eq!(r.token_env, "GITHUB_TOKEN");
        assert!(r.dockerfile.is_none() && r.extra_args.is_empty());
    }

    #[test]
    fn legacy_maps_to_one_repo() {
        let legacy = r#"
state_file = "s.json"
[github]
repo = "a/b"
token_env = "MY_TOKEN"
[pool]
size = 2
labels = ["x"]
name_prefix = "bee"
runner_group_id = 7
[container]
engine = "docker"
image = "img:1"
extra_args = ["--cpus=2"]
jit_env = "J"
[backoff]
min_secs = 3
max_secs = 60
"#;
        let cfg = Config::parse(legacy).unwrap();
        assert_eq!(cfg.engine, "docker");
        assert_eq!(cfg.state_file, Some(PathBuf::from("s.json")));
        assert_eq!(cfg.backoff.min_secs, 3);
        assert_eq!(
            cfg.repos,
            vec![RepoConfig {
                repo: Some("a/b".into()),
                org: None,
                enabled: true,
                image: "img:1".into(),
                dockerfile: None,
                build_context: None,
                size: 2,
                labels: vec!["x".into()],
                extra_args: vec!["--cpus=2".into()],
                isolation: Isolation::Strict,
                nested_containers: false,
                allowed_egress_ports: vec![],
                cpus: None,
                memory_mb: None,
                pids: default_pids(),
                job_timeout_minutes: default_job_timeout(),
                disk_gb: default_disk_gb(),
                min_free_disk_gb: default_min_free_disk_gb(),
                name_prefix: "bee".into(),
                runner_group_id: 7,
                command: None,
                jit_env: "J".into(),
                token_env: "MY_TOKEN".into(),
                api_url: default_api(),
                cache: None,
            }]
        );
    }

    #[test]
    fn cache_defaults_are_10gb_and_7_days_and_it_is_off_without_an_image() {
        let none = Config::parse("[[repo]]\nrepo = \"a/b\"\n").unwrap();
        assert!(none.repos[0].cache.is_none());
        let c = Config::parse("[[repo]]\nrepo = \"a/b\"\n[repo.cache]\nimage = \"x\"\n").unwrap();
        let cache = c.repos[0].cache.clone().unwrap();
        assert_eq!(cache.max_size_gb, 10);
        assert_eq!(cache.cleanup_days, 7);
        let bare = Config::parse("[[repo]]\nrepo = \"a/b\"\n[repo.cache]\n").unwrap();
        assert_eq!(bare.repos[0].cache.as_ref().unwrap().image, None);
    }

    #[test]
    fn isolation_is_strict_unless_written_custom() {
        let plain = Config::parse(&one("")).unwrap();
        assert!(plain.repos[0].is_strict());
        assert!(!plain.repos[0].nested_containers);
        let custom = Config::parse(&one("isolation=\"custom\"\nnested_containers=true\n")).unwrap();
        assert!(!custom.repos[0].is_strict());
        assert!(custom.repos[0].nested_containers);
        assert!(Config::parse(&one("isolation=\"loose\"\n")).is_err());
    }

    #[test]
    fn legacy_layout_can_say_custom() {
        let cfg = Config::parse(
            "[github]\nrepo=\"a/b\"\n[container]\nisolation=\"custom\"\nnested_containers=true\n",
        )
        .unwrap();
        assert!(!cfg.repos[0].is_strict());
        assert!(cfg.repos[0].nested_containers);
    }

    #[test]
    fn legacy_minimal_uses_defaults() {
        let cfg = Config::parse("[github]\norg = \"acme\"\n").unwrap();
        assert_eq!(cfg.repos[0].scope().unwrap(), "orgs/acme");
        assert_eq!(cfg.repos[0].token_env, "GITHUB_TOKEN");
    }

    #[test]
    fn rejects_bad_values() {
        let bad = |t: &str| Config::parse(t).unwrap_err().to_string();
        // legacy
        assert!(Config::parse("[github]\n").is_err());
        assert!(Config::parse("[github]\nrepo=\"a\"\n").is_err());
        assert!(Config::parse("[github]\nrepo=\"a/b\"\norg=\"c\"\n").is_err());
        assert!(Config::parse("[github]\nrepo=\"a/b\"\n[pool]\nsize=0\n").is_err());
        assert!(Config::parse("[github]\nrepo=\"a/b\"\n[container]\nengine=\"lxc\"\n").is_err());
        assert!(Config::parse("[github]\nrepo=\"a/b\"\nbogus=1\n").is_err());
        // multi
        assert!(bad("[[repo]]\n").contains("[[repo]] #1"));
        assert!(Config::parse("[[repo]]\nrepo=\"a/b\"\norg=\"c\"\n").is_err());
        assert!(Config::parse("[[repo]]\nrepo=\"a\"\n").is_err());
        assert!(Config::parse(&one("size=0\n")).is_err());
        assert!(Config::parse(&one("labels=[]\n")).is_err());
        assert!(Config::parse(&one("bogus=1\n")).is_err());
        assert!(Config::parse(&format!("engine=\"lxc\"\n{}", one(""))).is_err());
        assert!(Config::parse(&format!("[backoff]\nmin_secs=9\nmax_secs=3\n{}", one(""))).is_err());
        assert!(bad(&format!("{}{}", one(""), one(""))).contains("duplicate"));
    }

    #[test]
    fn dockerfile_parses() {
        let cfg = Config::parse(&one("dockerfile=\"x/Dockerfile\"\n")).unwrap();
        assert_eq!(
            cfg.repos[0].dockerfile.clone().unwrap(),
            PathBuf::from("x/Dockerfile")
        );
    }

    fn scratch_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("runpool-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn save_round_trips_atomically() {
        let dir = scratch_dir("save");
        let path = dir.join("nested").join("config.toml");
        let cfg = Config::parse(MULTI).unwrap();
        cfg.save(&path).unwrap();
        assert_eq!(
            Config::parse(&std::fs::read_to_string(&path).unwrap()).unwrap(),
            cfg
        );
        // Overwrite works and leaves no temp file behind.
        cfg.save(&path).unwrap();
        let names: Vec<_> = std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, ["config.toml"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_refuses_invalid_config() {
        let dir = scratch_dir("invalid");
        let mut cfg = Config::parse(MULTI).unwrap();
        cfg.repos[0].size = 0;
        assert!(cfg.save(&dir.join("config.toml")).is_err());
        assert!(!dir.join("config.toml").exists());
    }

    #[test]
    fn load_resolves_relative_paths_and_state_file() {
        let dir = scratch_dir("load");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("runpool.toml");
        std::fs::write(
            &path,
            "[github]\nrepo=\"a/b\"\n[container]\ndockerfile=\"D\"\n",
        )
        .unwrap();
        let cfg = Config::load(&path).unwrap();
        assert_eq!(cfg.repos[0].dockerfile, Some(dir.join("D")));
        assert_eq!(cfg.state_file, Some(dir.join("runpool.state.json")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
