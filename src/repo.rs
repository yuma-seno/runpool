//! `runpool repo add|rm|list|show|set|enable|disable`.
//!
//! With the resident process running every command goes through its API (immediate effect).
//! Without it the config file is edited directly (atomic save) and a change exits 3: saved,
//! but not applied live.

use crate::config::{self, Config, Isolation, RepoConfig};
use crate::daemon_client::{ClientError, DaemonClient};
use crate::output::{CliError, EXIT_FAILURE, EXIT_NOT_APPLIED};
use crate::runtime::RuntimeFiles;
use clap::{Args, Subcommand};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Subcommand)]
pub enum RepoCmd {
    /// Add a repository (or, with --org, an organisation) to the pool configuration.
    Add(AddArgs),
    /// Remove a repository; its running runners are drained first.
    Rm(RmArgs),
    /// List configured repositories.
    List,
    /// Show one repository's settings and state.
    Show {
        /// `owner/name` or an organisation name.
        repo: String,
    },
    /// Change settings of a configured repository (lists given here replace the old ones).
    Set(SetArgs),
    /// Enable a repository; the pool starts at once when the resident process runs.
    Enable(ToggleArgs),
    /// Disable a repository; its pool drains at once when the resident process runs.
    Disable(ToggleArgs),
}

#[derive(Args)]
pub struct AddArgs {
    /// `owner/name`.
    #[arg(required_unless_present = "org", conflicts_with = "org")]
    repo: Option<String>,
    /// Add an organisation-level pool instead of a repository.
    #[arg(long)]
    org: Option<String>,
    #[arg(long)]
    image: Option<String>,
    /// Build this Dockerfile for the pool instead of pulling `--image`.
    #[arg(long)]
    dockerfile: Option<PathBuf>,
    #[arg(long)]
    size: Option<usize>,
    /// Prefix of runner and container names.
    #[arg(long)]
    name_prefix: Option<String>,
    /// Runner label; repeat for several (replaces the default labels).
    #[arg(long = "label", value_name = "L")]
    labels: Vec<String>,
    /// `strict` (the default) or `custom`.
    #[arg(long)]
    isolation: Option<Isolation>,
    /// Jobs run containers inside the runner.
    #[arg(long)]
    nested_containers: bool,
    /// Add the entry without starting its pool.
    #[arg(long)]
    disabled: bool,
    /// Print the change as JSON without making it.
    #[arg(long)]
    dry_run: bool,
}

#[derive(Args)]
pub struct RmArgs {
    repo: String,
    #[arg(long)]
    dry_run: bool,
}

#[derive(Args)]
pub struct SetArgs {
    repo: String,
    #[arg(long)]
    image: Option<String>,
    /// Build this Dockerfile for the pool instead of pulling `image`.
    #[arg(long)]
    dockerfile: Option<PathBuf>,
    #[arg(long)]
    size: Option<usize>,
    /// Prefix of runner and container names.
    #[arg(long)]
    name_prefix: Option<String>,
    /// Runner label; repeat for several (replaces the current labels).
    #[arg(long = "label", value_name = "L")]
    labels: Vec<String>,
    /// Extra container-engine argument; repeat for several (replaces the current ones).
    #[arg(long = "extra-arg", value_name = "ARG", allow_hyphen_values = true)]
    extra_args: Vec<String>,
    /// `strict` or `custom`.
    #[arg(long)]
    isolation: Option<Isolation>,
    /// Jobs run containers inside the runner; `--nested-containers=false` turns it off.
    #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true")]
    nested_containers: Option<bool>,
    #[arg(long)]
    dry_run: bool,
}

#[derive(Args)]
pub struct ToggleArgs {
    repo: String,
    /// Only save the change; the pool follows on the next reload/restart.
    #[arg(long)]
    no_apply: bool,
    #[arg(long)]
    dry_run: bool,
}

/// Looks up a token for a repo, when one is available.
pub type TokenFor = Box<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// Everything a command touches, injectable for tests.
pub struct Env {
    pub config_path: PathBuf,
    pub runtime: RuntimeFiles,
    /// Where the public/private lookup goes (a repo's own `api_url` is not set by these commands).
    pub api_url: String,
    /// A token for `repo`, when one is available.
    pub token_for: TokenFor,
}

impl Env {
    pub fn from_env(config: Option<PathBuf>) -> anyhow::Result<Self> {
        use crate::auth::{StoreProvider, TokenProvider};
        use anyhow::Context;
        Ok(Self {
            config_path: match config {
                Some(p) => p,
                None => config::config_path().context("cannot determine the config directory")?,
            },
            runtime: RuntimeFiles::new(RuntimeFiles::default_dir()?),
            api_url: "https://api.github.com".into(),
            token_for: Box::new(|repo| {
                let ctx = crate::token::Ctx::from_env().ok()?;
                let provider = StoreProvider {
                    store: ctx.store.as_ref(),
                    env_token: ctx.env_token.clone(),
                };
                let t = provider.token(repo).ok().flatten()?;
                Some(t.expose().to_string())
            }),
        })
    }
}

pub struct Outcome {
    pub value: Value,
    pub human: String,
    /// 0, or 3 when the change was saved to the file only.
    pub exit: i32,
}

/// Print the outcome: warnings and notes on stderr, the result on stdout.
pub fn emit(json: bool, out: &Outcome) {
    for w in out.value["warnings"].as_array().into_iter().flatten() {
        if let Some(w) = w.as_str() {
            eprintln!("warning: {w}");
        }
    }
    if out.exit == EXIT_NOT_APPLIED {
        eprintln!("note: the runpool resident process is not running; the config file was updated but nothing was applied live");
    }
    crate::output::print_ok(json, &out.value, &out.human);
}

enum Backend {
    Live(DaemonClient),
    File,
}

fn client_err(e: ClientError) -> CliError {
    match e {
        ClientError::Unauthorized => CliError::auth("the resident process rejected the API key")
            .hint("restart runpool so it writes a fresh key file"),
        ClientError::NotRunning => CliError::new(
            "daemon_not_running",
            EXIT_FAILURE,
            "the runpool resident process stopped answering",
        ),
        ClientError::Api {
            status,
            code,
            message,
        } => match (status, code.as_str()) {
            (404, _) => CliError::new("not_found", EXIT_FAILURE, message),
            (409, _) => CliError::new("conflict", EXIT_FAILURE, message),
            (422, _) => CliError::bad_args(message),
            _ => CliError::new("api", EXIT_FAILURE, message),
        },
        ClientError::Other(m) => CliError::new("failure", EXIT_FAILURE, m),
    }
}

fn not_found(id: &str) -> CliError {
    CliError::new(
        "not_found",
        EXIT_FAILURE,
        format!("no repo {id:?} in the configuration"),
    )
    .hint("see `runpool repo list`")
}

fn load_file(path: &Path) -> Result<Config, CliError> {
    // A missing file is an empty configuration, so the first `repo add` creates it.
    if !path.exists() {
        return Config::parse("").map_err(|e| CliError::bad_args(format!("{e:#}")));
    }
    Config::load(path).map_err(|e| CliError::bad_args(format!("{e:#}")))
}

fn status_json(r: &RepoConfig) -> Value {
    json!({
        "id": r.display_name(),
        "kind": if r.org.is_some() { "org" } else { "repo" },
        "enabled": r.enabled,
        "size": r.size,
        "image": r.image,
        "labels": r.labels,
        "isolation": r.isolation,
        "nested_containers": r.nested_containers,
        "state": if r.enabled { "stopped" } else { "disabled" },
        "error": null,
        "slots": [],
    })
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(String::from))
        .collect()
}

impl Backend {
    async fn connect(env: &Env) -> Result<Self, CliError> {
        let client = match DaemonClient::locate(&env.runtime) {
            Ok(c) => c,
            Err(ClientError::NotRunning) => return Ok(Self::File),
            Err(e) => return Err(client_err(e)),
        };
        match client.health().await {
            Ok(_) => Ok(Self::Live(client)),
            Err(ClientError::NotRunning) => Ok(Self::File),
            Err(e) => Err(client_err(e)),
        }
    }

    fn source(&self) -> &'static str {
        match self {
            Self::Live(_) => "daemon",
            Self::File => "file",
        }
    }

    async fn get(&self, env: &Env, id: &str) -> Result<Option<RepoConfig>, CliError> {
        match self {
            Self::Live(c) => match c.get(&format!("/v1/repos/{id}")).await {
                Ok(v) => serde_json::from_value(v["config"].clone())
                    .map(Some)
                    .map_err(|e| CliError::new("failure", EXIT_FAILURE, e.to_string())),
                Err(ClientError::Api { status: 404, .. }) => Ok(None),
                Err(e) => Err(client_err(e)),
            },
            Self::File => Ok(load_file(&env.config_path)?
                .repos
                .into_iter()
                .find(|r| r.display_name() == id)),
        }
    }
}

/// Enough of a change to make it either way (through the API, or on the file).
enum Op {
    Add(RepoConfig),
    Replace(RepoConfig),
    Remove,
    Enabled { enabled: bool, now: bool },
}

struct Plan {
    id: String,
    op: Op,
    before: Option<RepoConfig>,
    after: Option<RepoConfig>,
    warnings: Vec<String>,
    dry_run: bool,
}

fn diff(before: &Option<RepoConfig>, after: &Option<RepoConfig>) -> Vec<Value> {
    let to = |r: &Option<RepoConfig>| r.as_ref().map_or(Value::Null, |r| json!(r));
    let (b, a) = (to(before), to(after));
    match (&b, &a) {
        (Value::Object(bo), Value::Object(ao)) => {
            let mut keys: Vec<&String> = bo.keys().chain(ao.keys()).collect();
            keys.sort();
            keys.dedup();
            keys.into_iter()
                .filter(|k| bo.get(*k) != ao.get(*k))
                .map(|k| json!({"field": k, "before": bo.get(k), "after": ao.get(k)}))
                .collect()
        }
        _ if b != a => vec![json!({"field": "(entry)", "before": b, "after": a})],
        _ => vec![],
    }
}

fn apply_file(path: &Path, op: &Op, id: &str) -> Result<(), CliError> {
    let mut cfg = load_file(path)?;
    match op {
        Op::Add(r) => cfg.repos.push(r.clone()),
        Op::Replace(r) => {
            if let Some(slot) = cfg.repos.iter_mut().find(|x| x.display_name() == id) {
                *slot = r.clone();
            }
        }
        Op::Remove => cfg.repos.retain(|r| r.display_name() != id),
        Op::Enabled { enabled, .. } => {
            if let Some(slot) = cfg.repos.iter_mut().find(|x| x.display_name() == id) {
                slot.enabled = *enabled;
            }
        }
    }
    cfg.validate()
        .map_err(|e| CliError::bad_args(format!("{e:#}")))?;
    cfg.save(path)
        .map_err(|e| CliError::new("failure", EXIT_FAILURE, format!("{e:#}")))
}

/// Returns `(applied, warnings)` as the daemon reports them.
async fn apply_live(c: &DaemonClient, op: &Op, id: &str) -> Result<(bool, Vec<String>), CliError> {
    let path = format!("/v1/repos/{id}");
    let v = match op {
        Op::Add(r) => c.post("/v1/repos", &json!(r)).await,
        Op::Replace(r) => {
            c.request(reqwest::Method::PUT, &path, Some(&json!(r)))
                .await
        }
        Op::Remove => c.request(reqwest::Method::DELETE, &path, None).await,
        Op::Enabled { enabled, now } => {
            let route = if *enabled {
                "/v1/enable"
            } else {
                "/v1/disable"
            };
            c.post(route, &json!({"id": id, "now": now})).await
        }
    }
    .map_err(client_err)?;
    Ok((
        v["applied"].as_bool().unwrap_or(true),
        strings(&v["warnings"]),
    ))
}

async fn execute(env: &Env, backend: &Backend, plan: Plan) -> Result<Outcome, CliError> {
    let Plan {
        id,
        op,
        before,
        after,
        mut warnings,
        dry_run,
    } = plan;
    let changed = before != after;
    let mut applied = true;
    if dry_run {
        applied = false;
    } else {
        // Unless --no-apply, an unchanged enable/disable still asks the daemon to reconcile.
        let live_now =
            matches!(op, Op::Enabled { now: true, .. }) && matches!(backend, Backend::Live(_));
        if changed || live_now {
            match backend {
                Backend::Live(c) => {
                    let (a, w) = apply_live(c, &op, &id).await?;
                    applied = a;
                    warnings.extend(w);
                }
                Backend::File if changed => {
                    apply_file(&env.config_path, &op, &id)?;
                    applied = false;
                }
                Backend::File => {}
            }
        }
    }
    let mut value = json!({
        "ok": true,
        "id": id,
        "changed": changed,
        "applied": applied,
        "dry_run": dry_run,
        "source": backend.source(),
        "warnings": warnings,
        "repo": after,
    });
    let changes = diff(&before, &after);
    if dry_run {
        value["diff"] = json!(changes);
    }
    let human = if !changed {
        format!("{id}: no change")
    } else if dry_run {
        let lines: Vec<String> = changes
            .iter()
            .map(|c| {
                format!(
                    "  {}: {} -> {}",
                    c["field"].as_str().unwrap_or(""),
                    c["before"],
                    c["after"]
                )
            })
            .collect();
        format!("{id}: would change\n{}", lines.join("\n"))
    } else {
        let what = match &op {
            Op::Add(_) => "added",
            Op::Replace(_) => "updated",
            Op::Remove => "removed",
            Op::Enabled { enabled: true, .. } => "enabled",
            Op::Enabled { enabled: false, .. } => "disabled",
        };
        let tail = if applied {
            ""
        } else {
            " (saved; not applied live)"
        };
        format!("{id}: {what}{tail}")
    };
    let exit = if changed && !dry_run && matches!(backend, Backend::File) {
        EXIT_NOT_APPLIED
    } else {
        0
    };
    Ok(Outcome { value, human, exit })
}

/// Self-hosted runners on a public repository run fork pull requests' code on this machine.
async fn public_warning(env: &Env, repo: &str) -> Option<String> {
    let token = (env.token_for)(repo)?;
    let http = reqwest::Client::builder()
        .user_agent(concat!("runpool/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(10))
        .build()
        .ok()?;
    let resp = http
        .get(format!(
            "{}/repos/{repo}",
            env.api_url.trim_end_matches('/')
        ))
        .bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let v: Value = resp.json().await.ok()?;
    (v["private"].as_bool() == Some(false)).then(|| {
        format!(
            "{repo} is a PUBLIC repository: a pull request from a fork can run arbitrary code on \
             this machine through a self-hosted runner. Require approval for fork pull requests \
             or use a private repository."
        )
    })
}

/// The resident process has another working directory than this shell.
fn absolute_dockerfile(d: &std::path::Path) -> Result<PathBuf, CliError> {
    std::path::absolute(d).map_err(|e| CliError::bad_args(format!("bad --dockerfile path: {e}")))
}

fn new_repo(args: &AddArgs) -> Result<RepoConfig, CliError> {
    let mut v = match (&args.repo, &args.org) {
        (Some(r), None) => json!({"repo": r}),
        (None, Some(o)) => json!({"org": o}),
        _ => return Err(CliError::bad_args("give either <owner/repo> or --org ORG")),
    };
    if let Some(i) = &args.image {
        v["image"] = json!(i);
    }
    if let Some(s) = args.size {
        v["size"] = json!(s);
    }
    if let Some(p) = &args.name_prefix {
        v["name_prefix"] = json!(p);
    }
    if !args.labels.is_empty() {
        v["labels"] = json!(args.labels);
    }
    if args.disabled {
        v["enabled"] = json!(false);
    }
    if let Some(i) = args.isolation {
        v["isolation"] = json!(i);
    }
    if args.nested_containers {
        v["nested_containers"] = json!(true);
    }
    if let Some(d) = &args.dockerfile {
        v["dockerfile"] = json!(absolute_dockerfile(d)?);
    }
    let repo: RepoConfig =
        serde_json::from_value(v).map_err(|e| CliError::bad_args(e.to_string()))?;
    repo.validate()
        .map_err(|e| CliError::bad_args(format!("{e:#}")))?;
    Ok(repo)
}

pub async fn run(cmd: RepoCmd, env: &Env) -> Result<Outcome, CliError> {
    let backend = Backend::connect(env).await?;
    match cmd {
        RepoCmd::Add(args) => {
            let repo = new_repo(&args)?;
            let id = repo.display_name();
            let before = backend.get(env, &id).await?;
            if let Some(existing) = &before {
                if *existing != repo {
                    return Err(CliError::new(
                        "conflict",
                        EXIT_FAILURE,
                        format!("{id} is already configured with different settings"),
                    )
                    .hint("change it with `runpool repo set`"));
                }
            }
            let mut warnings = vec![];
            if before.is_none() {
                if let Some(r) = &repo.repo {
                    // Failing to find out must not block the add.
                    warnings.extend(public_warning(env, r).await);
                }
            }
            let plan = Plan {
                id,
                op: Op::Add(repo.clone()),
                before: before.clone(),
                after: Some(repo),
                warnings,
                dry_run: args.dry_run,
            };
            execute(env, &backend, plan).await
        }
        RepoCmd::Rm(args) => {
            let before = backend.get(env, &args.repo).await?;
            let plan = Plan {
                id: args.repo,
                op: Op::Remove,
                before,
                after: None,
                warnings: vec![],
                dry_run: args.dry_run,
            };
            execute(env, &backend, plan).await
        }
        RepoCmd::Set(args) => {
            if args.image.is_none()
                && args.dockerfile.is_none()
                && args.size.is_none()
                && args.name_prefix.is_none()
                && args.labels.is_empty()
                && args.extra_args.is_empty()
                && args.isolation.is_none()
                && args.nested_containers.is_none()
            {
                return Err(CliError::bad_args(
                    "nothing to change: give --image, --dockerfile, --size, --name-prefix, --label, --extra-arg, --isolation or --nested-containers",
                ));
            }
            let before = backend
                .get(env, &args.repo)
                .await?
                .ok_or_else(|| not_found(&args.repo))?;
            let mut after = before.clone();
            if let Some(i) = args.image {
                after.image = i;
            }
            if let Some(d) = args.dockerfile {
                after.dockerfile = Some(absolute_dockerfile(&d)?);
            }
            if let Some(s) = args.size {
                after.size = s;
            }
            if let Some(p) = args.name_prefix {
                after.name_prefix = p;
            }
            if !args.labels.is_empty() {
                after.labels = args.labels;
            }
            if !args.extra_args.is_empty() {
                after.extra_args = args.extra_args;
            }
            if let Some(i) = args.isolation {
                after.isolation = i;
            }
            if let Some(n) = args.nested_containers {
                after.nested_containers = n;
            }
            after
                .validate()
                .map_err(|e| CliError::bad_args(format!("{e:#}")))?;
            let plan = Plan {
                id: args.repo,
                op: Op::Replace(after.clone()),
                before: Some(before),
                after: Some(after),
                warnings: vec![],
                dry_run: args.dry_run,
            };
            execute(env, &backend, plan).await
        }
        RepoCmd::Enable(a) => toggle(env, &backend, a, true).await,
        RepoCmd::Disable(a) => toggle(env, &backend, a, false).await,
        RepoCmd::List => list(env, &backend).await,
        RepoCmd::Show { repo } => show(env, &backend, &repo).await,
    }
}

async fn toggle(
    env: &Env,
    backend: &Backend,
    args: ToggleArgs,
    enabled: bool,
) -> Result<Outcome, CliError> {
    let before = backend
        .get(env, &args.repo)
        .await?
        .ok_or_else(|| not_found(&args.repo))?;
    let mut after = before.clone();
    after.enabled = enabled;
    let plan = Plan {
        id: args.repo,
        op: Op::Enabled {
            enabled,
            now: !args.no_apply,
        },
        before: Some(before),
        after: Some(after),
        warnings: vec![],
        dry_run: args.dry_run,
    };
    execute(env, backend, plan).await
}

async fn list(env: &Env, backend: &Backend) -> Result<Outcome, CliError> {
    let (repos, warnings) = match backend {
        Backend::Live(c) => {
            let v = c.get("/v1/repos").await.map_err(client_err)?;
            (v["repos"].clone(), strings(&v["warnings"]))
        }
        Backend::File => {
            let cfg = load_file(&env.config_path)?;
            (
                json!(cfg.repos.iter().map(status_json).collect::<Vec<_>>()),
                vec![],
            )
        }
    };
    let mut human: Vec<String> = repos
        .as_array()
        .into_iter()
        .flatten()
        .map(|r| {
            format!(
                "{:<32} {:<5} size={} {:<6} {}",
                r["id"].as_str().unwrap_or(""),
                r["kind"].as_str().unwrap_or(""),
                r["size"],
                r["isolation"].as_str().unwrap_or(""),
                r["state"].as_str().unwrap_or("")
            )
        })
        .collect();
    if human.is_empty() {
        human.push("no repositories configured".into());
    }
    Ok(Outcome {
        value: json!({"ok": true, "source": backend.source(), "repos": repos, "warnings": warnings}),
        human: human.join("\n"),
        exit: 0,
    })
}

async fn show(env: &Env, backend: &Backend, id: &str) -> Result<Outcome, CliError> {
    let (repo, config, warnings) = match backend {
        Backend::Live(c) => {
            let v = c
                .get(&format!("/v1/repos/{id}"))
                .await
                .map_err(|e| match e {
                    ClientError::Api { status: 404, .. } => not_found(id),
                    e => client_err(e),
                })?;
            (
                v["repo"].clone(),
                v["config"].clone(),
                strings(&v["warnings"]),
            )
        }
        Backend::File => {
            let r = backend.get(env, id).await?.ok_or_else(|| not_found(id))?;
            (status_json(&r), json!(r), vec![])
        }
    };
    let human =
        serde_json::to_string_pretty(&json!({"repo": repo, "config": config})).unwrap_or_default();
    Ok(Outcome {
        value: json!({"ok": true, "source": backend.source(), "repo": repo, "config": config,
            "warnings": warnings}),
        human,
        exit: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api;
    use crate::daemon::testing::FakeFactory;
    use crate::daemon::Daemon;
    use crate::logbuf::LogBuffer;
    use crate::runtime::scratch_dir;
    use clap::Parser;
    use std::sync::Arc;

    #[derive(Parser)]
    struct T {
        #[command(subcommand)]
        cmd: RepoCmd,
    }

    fn parse(args: &[&str]) -> Result<RepoCmd, clap::Error> {
        let mut v = vec!["repo"];
        v.extend_from_slice(args);
        T::try_parse_from(v).map(|t| t.cmd)
    }

    fn cmd(args: &[&str]) -> RepoCmd {
        parse(args).unwrap_or_else(|e| panic!("{e}"))
    }

    const INITIAL: &str = "[[repo]]\nrepo = \"a/b\"\nsize = 2\n";

    struct Fixture {
        env: Env,
        fake: Arc<FakeFactory>,
    }

    impl Fixture {
        fn base(name: &str) -> (Env, std::path::PathBuf) {
            let dir = scratch_dir(name);
            std::fs::create_dir_all(&dir).unwrap();
            let config_path = dir.join("config.toml");
            std::fs::write(&config_path, INITIAL).unwrap();
            let env = Env {
                config_path,
                runtime: RuntimeFiles::new(dir.join("run")),
                api_url: "http://127.0.0.1:9".into(),
                token_for: Box::new(|_| None),
            };
            (env, dir)
        }

        /// No resident process: the file path.
        fn file(name: &str) -> Self {
            Self {
                env: Self::base(name).0,
                fake: Arc::default(),
            }
        }

        /// A real daemon behind the real router, on a free port.
        async fn live(name: &str) -> Self {
            let (env, _) = Self::base(name);
            let fake = Arc::new(FakeFactory::default());
            let cfg = Config::load(&env.config_path).unwrap();
            let daemon = Daemon::new(fake.clone(), env.config_path.clone(), cfg, LogBuffer::new());
            daemon.start_enabled().await;
            let listener = api::bind("127.0.0.1:0".parse().unwrap()).await.unwrap();
            let port = listener.local_addr().unwrap().port();
            let key = {
                std::fs::create_dir_all(env.runtime.dir()).unwrap();
                env.runtime.write_key().unwrap()
            };
            env.runtime
                .write_endpoint(&crate::runtime::Endpoint { port, pid: 1 })
                .unwrap();
            let app = api::router(
                daemon,
                key,
                Arc::new(crate::token::Ctx {
                    store: Box::new(crate::auth::testing::MemoryStore::default()),
                    dir: std::env::temp_dir(),
                    env_token: None,
                }),
            );
            tokio::spawn(async move { axum::serve(listener, app).await });
            Self { env, fake }
        }

        fn with_github(mut self, private: Option<bool>, token: bool) -> Self {
            let port = github_mock(private);
            self.env.api_url = format!("http://127.0.0.1:{port}");
            self.env.token_for = Box::new(move |_| token.then(|| "t".to_string()));
            self
        }

        async fn run(&self, args: &[&str]) -> Result<Outcome, CliError> {
            run(cmd(args), &self.env).await
        }

        fn saved(&self) -> Config {
            Config::load(&self.env.config_path).unwrap()
        }
    }

    /// A GitHub stand-in answering `GET /repos/{owner}/{name}`; returns its port.
    fn github_mock(private: Option<bool>) -> u16 {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let app = axum::Router::new().route(
            "/repos/:owner/:name",
            axum::routing::get(move || async move {
                match private {
                    Some(p) => axum::Json(json!({"private": p})).into_response(),
                    None => axum::http::StatusCode::NOT_FOUND.into_response(),
                }
            }),
        );
        use axum::response::IntoResponse;
        tokio::spawn(async move {
            axum::serve(tokio::net::TcpListener::from_std(listener).unwrap(), app)
                .await
                .unwrap()
        });
        port
    }

    async fn eventually(mut ok: impl FnMut() -> bool) {
        for _ in 0..200 {
            if ok() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("condition not reached");
    }

    fn names(c: &Config) -> Vec<String> {
        c.repos.iter().map(|r| r.display_name()).collect()
    }

    #[tokio::test]
    async fn add_live_applies_immediately() {
        let f = Fixture::live("repo-add-live").await;
        let out = f
            .run(&["add", "c/d", "--size", "3", "--label", "x"])
            .await
            .unwrap();
        assert_eq!(out.exit, 0);
        assert_eq!(out.value["changed"], true);
        assert_eq!(out.value["applied"], true);
        assert_eq!(out.value["source"], "daemon");
        assert_eq!(
            f.fake
                .started
                .lock()
                .unwrap()
                .last()
                .unwrap()
                .display_name(),
            "c/d"
        );
        let c = f.saved();
        assert_eq!(names(&c), ["a/b", "c/d"]);
        assert_eq!(c.repos[1].size, 3);
        assert_eq!(c.repos[1].labels, ["x"]);
    }

    #[tokio::test]
    async fn add_org_and_disabled() {
        let f = Fixture::live("repo-add-org").await;
        let out = f
            .run(&["add", "--org", "acme", "--disabled"])
            .await
            .unwrap();
        assert_eq!(out.value["changed"], true);
        let c = f.saved();
        assert_eq!(c.repos[1].org.as_deref(), Some("acme"));
        assert!(!c.repos[1].enabled);
        assert_eq!(
            f.fake.started.lock().unwrap().len(),
            1,
            "a disabled entry starts no pool"
        );
    }

    #[tokio::test]
    async fn add_file_only_exits_3_and_saves() {
        let f = Fixture::file("repo-add-file");
        let out = f.run(&["add", "c/d"]).await.unwrap();
        assert_eq!(out.exit, EXIT_NOT_APPLIED);
        assert_eq!(out.value["applied"], false);
        assert_eq!(out.value["source"], "file");
        assert_eq!(names(&f.saved()), ["a/b", "c/d"]);
    }

    #[tokio::test]
    async fn isolation_and_nested_containers_are_set_from_the_command_line() {
        let f = Fixture::file("repo-isolation");
        f.run(&["add", "c/d", "--isolation", "custom", "--nested-containers"])
            .await
            .unwrap();
        let added = f.saved().repos[1].clone();
        assert!(!added.is_strict() && added.nested_containers);
        f.run(&[
            "set",
            "c/d",
            "--isolation",
            "strict",
            "--nested-containers=false",
        ])
        .await
        .unwrap();
        let changed = f.saved().repos[1].clone();
        assert!(changed.is_strict() && !changed.nested_containers);
    }

    #[tokio::test]
    async fn list_shows_each_repos_isolation_with_and_without_the_daemon() {
        for f in [
            Fixture::file("repo-list-isolation-file"),
            Fixture::live("repo-list-isolation-live").await,
        ] {
            let out = f.run(&["list"]).await.unwrap();
            assert_eq!(out.value["repos"][0]["isolation"], "strict");
            assert_eq!(out.value["repos"][0]["nested_containers"], false);
        }
    }

    #[tokio::test]
    async fn add_creates_a_missing_config_file() {
        let f = Fixture::file("repo-add-new");
        std::fs::remove_file(&f.env.config_path).unwrap();
        let out = f.run(&["add", "c/d"]).await.unwrap();
        assert_eq!(out.exit, EXIT_NOT_APPLIED);
        assert_eq!(names(&f.saved()), ["c/d"]);
    }

    #[tokio::test]
    async fn add_is_idempotent_and_conflicts_on_different_settings() {
        for f in [
            Fixture::live("repo-idem-live").await,
            Fixture::file("repo-idem-file"),
        ] {
            let out = f.run(&["add", "a/b", "--size", "2"]).await.unwrap();
            assert_eq!(out.value["changed"], false);
            assert_eq!(
                out.exit, 0,
                "nothing changed, so nothing was left unapplied"
            );
            let e = f.run(&["add", "a/b", "--size", "9"]).await.err().unwrap();
            assert_eq!((e.code, e.exit), ("conflict", EXIT_FAILURE));
            assert_eq!(f.saved().repos[0].size, 2);
        }
    }

    #[tokio::test]
    async fn dry_run_reports_a_diff_and_changes_nothing() {
        for f in [
            Fixture::live("repo-dry-live").await,
            Fixture::file("repo-dry-file"),
        ] {
            let add = f.run(&["add", "c/d", "--dry-run"]).await.unwrap();
            assert_eq!(
                (
                    add.exit,
                    add.value["dry_run"].clone(),
                    add.value["changed"].clone()
                ),
                (0, json!(true), json!(true))
            );
            assert_eq!(add.value["diff"][0]["field"], "(entry)");
            let set = f
                .run(&["set", "a/b", "--size", "7", "--dry-run"])
                .await
                .unwrap();
            assert_eq!(
                set.value["diff"],
                json!([{"field": "size", "before": 2, "after": 7}])
            );
            let rm = f.run(&["rm", "a/b", "--dry-run"]).await.unwrap();
            assert_eq!(rm.value["changed"], true);
            let dis = f.run(&["disable", "a/b", "--dry-run"]).await.unwrap();
            assert_eq!(dis.value["diff"][0]["field"], "enabled");
            assert_eq!(names(&f.saved()), ["a/b"]);
            assert_eq!(f.saved().repos[0].size, 2);
            assert!(f.saved().repos[0].enabled);
        }
    }

    #[tokio::test]
    async fn set_live_and_file() {
        let f = Fixture::live("repo-set-live").await;
        let out = f
            .run(&[
                "set",
                "a/b",
                "--image",
                "img:2",
                "--size",
                "5",
                "--name-prefix",
                "bee",
                "--label",
                "l1",
                "--label",
                "l2",
                "--extra-arg",
                "--cpus=2",
            ])
            .await
            .unwrap();
        assert_eq!((out.exit, out.value["changed"].clone()), (0, json!(true)));
        let r = &f.saved().repos[0];
        assert_eq!((r.image.as_str(), r.size), ("img:2", 5));
        assert_eq!(r.name_prefix, "bee");
        assert_eq!(r.labels, ["l1", "l2"]);
        assert_eq!(r.extra_args, ["--cpus=2"]);
        let fake = f.fake.clone();
        eventually(|| fake.started.lock().unwrap().len() == 2).await; // restarted with the new settings
        let again = f.run(&["set", "a/b", "--size", "5"]).await.unwrap();
        assert_eq!(again.value["changed"], false);

        let f = Fixture::file("repo-set-dockerfile");
        let out = f
            .run(&["set", "a/b", "--dockerfile", "ci/Dockerfile"])
            .await
            .unwrap();
        assert_eq!(out.value["changed"], true);
        let df = f.saved().repos[0].dockerfile.clone().unwrap();
        assert!(df.is_absolute() && df.ends_with("ci/Dockerfile"), "{df:?}");

        let f = Fixture::file("repo-set-file");
        let out = f.run(&["set", "a/b", "--size", "6"]).await.unwrap();
        assert_eq!(out.exit, EXIT_NOT_APPLIED);
        assert_eq!(f.saved().repos[0].size, 6);
        let again = f.run(&["set", "a/b", "--size", "6"]).await.unwrap();
        assert_eq!(
            (again.exit, again.value["changed"].clone()),
            (0, json!(false))
        );
    }

    #[tokio::test]
    async fn set_and_toggle_of_an_unknown_repo_is_not_found() {
        for f in [
            Fixture::live("repo-nf-live").await,
            Fixture::file("repo-nf-file"),
        ] {
            for args in [
                &["set", "x/y", "--size", "2"][..],
                &["enable", "x/y"],
                &["show", "x/y"],
            ] {
                let e = f.run(args).await.err().unwrap();
                assert_eq!((e.code, e.exit), ("not_found", EXIT_FAILURE), "{args:?}");
            }
        }
    }

    #[tokio::test]
    async fn rm_live_drains_and_is_idempotent() {
        let f = Fixture::live("repo-rm-live").await;
        let out = f.run(&["rm", "a/b"]).await.unwrap();
        assert_eq!((out.exit, out.value["changed"].clone()), (0, json!(true)));
        assert!(f.saved().repos.is_empty());
        let stopped = f.fake.stopped.clone();
        eventually(|| stopped.lock().unwrap().contains(&"a/b".to_string())).await;
        let again = f.run(&["rm", "a/b"]).await.unwrap();
        assert_eq!(again.value["changed"], false);
    }

    #[tokio::test]
    async fn rm_file_only_exits_3() {
        let f = Fixture::file("repo-rm-file");
        let out = f.run(&["rm", "a/b"]).await.unwrap();
        assert_eq!(out.exit, EXIT_NOT_APPLIED);
        assert!(f.saved().repos.is_empty());
        let again = f.run(&["rm", "a/b"]).await.unwrap();
        assert_eq!(
            (again.exit, again.value["changed"].clone()),
            (0, json!(false))
        );
    }

    #[tokio::test]
    async fn enable_disable_live_applies_unless_no_apply() {
        let f = Fixture::live("repo-toggle-live").await;
        let out = f.run(&["disable", "a/b"]).await.unwrap();
        assert_eq!((out.exit, out.value["applied"].clone()), (0, json!(true)));
        assert!(!f.saved().repos[0].enabled);
        let stopped = f.fake.stopped.clone();
        eventually(|| !stopped.lock().unwrap().is_empty()).await;
        let saved_only = f.run(&["enable", "a/b", "--no-apply"]).await.unwrap();
        assert_eq!(
            (
                saved_only.value["changed"].clone(),
                saved_only.value["applied"].clone()
            ),
            (json!(true), json!(false))
        );
        assert!(f.saved().repos[0].enabled);
        let same = f.run(&["enable", "a/b", "--no-apply"]).await.unwrap();
        assert_eq!(same.value["changed"], false);
    }

    #[tokio::test]
    async fn enable_disable_file_only_exits_3() {
        let f = Fixture::file("repo-toggle-file");
        let out = f.run(&["disable", "a/b"]).await.unwrap();
        assert_eq!(out.exit, EXIT_NOT_APPLIED);
        assert!(!f.saved().repos[0].enabled);
        let same = f.run(&["disable", "a/b"]).await.unwrap();
        assert_eq!(
            (same.exit, same.value["changed"].clone()),
            (0, json!(false))
        );
        let back = f.run(&["enable", "a/b"]).await.unwrap();
        assert_eq!(back.exit, EXIT_NOT_APPLIED);
    }

    #[tokio::test]
    async fn list_and_show_both_paths() {
        for (f, source) in [
            (Fixture::live("repo-ls-live").await, "daemon"),
            (Fixture::file("repo-ls-file"), "file"),
        ] {
            let l = f.run(&["list"]).await.unwrap();
            assert_eq!((l.exit, l.value["source"].clone()), (0, json!(source)));
            assert_eq!(l.value["repos"][0]["id"], "a/b");
            assert!(l.human.contains("a/b"));
            let s = f.run(&["show", "a/b"]).await.unwrap();
            assert_eq!(s.exit, 0);
            assert_eq!(s.value["config"]["repo"], "a/b");
            assert_eq!(s.value["repo"]["id"], "a/b");
        }
    }

    #[tokio::test]
    async fn adding_a_public_repo_warns() {
        for f in [
            Fixture::live("repo-pub-live")
                .await
                .with_github(Some(false), true),
            Fixture::file("repo-pub-file").with_github(Some(false), true),
        ] {
            let out = f.run(&["add", "c/d"]).await.unwrap();
            let w = out.value["warnings"].as_array().unwrap();
            assert_eq!(w.len(), 1);
            assert!(w[0].as_str().unwrap().contains("PUBLIC"));
            assert_eq!(out.value["changed"], true);
            let dry = f.run(&["add", "e/f", "--dry-run"]).await.unwrap();
            assert_eq!(dry.value["warnings"].as_array().unwrap().len(), 1);
        }
    }

    #[tokio::test]
    async fn no_warning_for_private_repo_unknown_visibility_or_no_token() {
        let cases = [
            (Some(true), true),   // private
            (None, true),         // lookup fails (404)
            (Some(false), false), // public, but no token to ask with
        ];
        for (i, (private, token)) in cases.into_iter().enumerate() {
            let f = Fixture::file(&format!("repo-nowarn-{i}")).with_github(private, token);
            let out = f.run(&["add", "c/d"]).await.unwrap();
            assert_eq!(out.value["warnings"], json!([]), "case {i}");
            assert_eq!(names(&f.saved()), ["a/b", "c/d"], "the add is not blocked");
        }
        // API unreachable.
        let f = Fixture::file("repo-nowarn-down");
        let mut f = f;
        f.env.token_for = Box::new(|_| Some("t".into()));
        let out = f.run(&["add", "c/d"]).await.unwrap();
        assert_eq!(out.value["warnings"], json!([]));
    }

    #[tokio::test]
    async fn invalid_values_exit_2() {
        let f = Fixture::file("repo-bad");
        for args in [
            &["add", "not-a-repo"][..],
            &["add", "c/d", "--size", "0"],
            &["add", "--org", "a/b"],
            &["set", "a/b"],
            &["set", "a/b", "--size", "0"],
        ] {
            let e = f.run(args).await.err().unwrap();
            assert_eq!((e.code, e.exit), ("bad_args", 2), "{args:?}");
        }
        assert_eq!(names(&f.saved()), ["a/b"]);
    }

    #[test]
    fn malformed_command_lines_exit_2() {
        for args in [
            &["add"][..],
            &["add", "c/d", "--org", "acme"],
            &["add", "c/d", "--size", "many"],
            &["rm"],
            &["show"],
            &["add", "c/d", "--bogus"],
        ] {
            let e = parse(args)
                .err()
                .unwrap_or_else(|| panic!("{args:?} parsed"));
            assert_eq!(e.exit_code(), 2, "{args:?}");
        }
        assert!(parse(&["set", "a/b", "--extra-arg", "--cpus=2"]).is_ok());
    }

    #[tokio::test]
    async fn a_rejected_key_exits_4() {
        let f = Fixture::live("repo-auth").await;
        std::fs::write(f.env.runtime.key_path(), "wrong").unwrap();
        let e = f.run(&["list"]).await.err().unwrap();
        assert_eq!(e.exit, 4);
    }
}
