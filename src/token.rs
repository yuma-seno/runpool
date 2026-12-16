//! `runpool token set|rm|status|check`.

use crate::auth::{self, CredentialStore, Source, StoreProvider, TokenProvider};
use crate::output::{CliError, EXIT_FAILURE};
use anyhow::Result;
use clap::{Args, Subcommand};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Subcommand)]
pub enum TokenCmd {
    /// Store a token (read from stdin or an environment variable, never from argv).
    Set(SetArgs),
    /// Remove a stored token.
    Rm(TargetArgs),
    /// Show which tokens are present and the last check result (never the value).
    Status {
        /// Also show which source would be used for this repo.
        repo: Option<String>,
    },
    /// Verify the resolved token has Administration access to a repo.
    Check {
        repo: String,
        #[arg(long, default_value = "https://api.github.com")]
        api_url: String,
    },
}

#[derive(Args)]
pub struct TargetArgs {
    /// `owner/name`.
    #[arg(required_unless_present = "default", conflicts_with = "default")]
    repo: Option<String>,
    /// Use the default token (`runpool/default`).
    #[arg(long)]
    default: bool,
    /// Report what would change without changing it.
    #[arg(long)]
    dry_run: bool,
}

#[derive(Args)]
pub struct SetArgs {
    #[command(flatten)]
    target: TargetArgs,
    /// Read the token from stdin.
    #[arg(long, conflicts_with = "from_env")]
    stdin: bool,
    /// Read the token from this environment variable.
    #[arg(long, value_name = "VAR")]
    from_env: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
struct CheckResult {
    ok: bool,
    at: u64,
}

/// Everything a command touches, injectable for tests.
pub struct Ctx {
    pub store: Box<dyn CredentialStore>,
    pub dir: PathBuf,
    pub env_token: Option<String>,
}

impl Ctx {
    pub fn from_env() -> Result<Self> {
        let dir = auth::config_dir()?;
        Ok(Self {
            store: auth::select_store(&dir),
            dir,
            env_token: std::env::var(auth::ENV_VAR).ok(),
        })
    }

    fn log_path(&self) -> PathBuf {
        self.dir.join("token-checks.json")
    }

    fn checks(&self) -> BTreeMap<String, CheckResult> {
        std::fs::read_to_string(self.log_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    fn save_checks(&self, m: &BTreeMap<String, CheckResult>) -> Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        std::fs::write(self.log_path(), serde_json::to_string(m)?)?;
        Ok(())
    }
}

fn target_key(t: &TargetArgs) -> Result<String, CliError> {
    match (&t.repo, t.default) {
        (Some(r), false) => {
            validate_repo(r)?;
            Ok(auth::key_for(Some(r)))
        }
        (None, true) => Ok(auth::key_for(None)),
        _ => Err(CliError::bad_args("give either <repo> or --default")),
    }
}

fn validate_repo(r: &str) -> Result<(), CliError> {
    let ok = matches!(r.split_once('/'), Some((o, n))
        if !o.is_empty() && !n.is_empty() && !n.contains('/') && !r.contains(char::is_whitespace));
    if ok {
        Ok(())
    } else {
        Err(CliError::bad_args(format!(
            "`{r}` is not of the form owner/name"
        )))
    }
}

fn store_err(e: anyhow::Error) -> CliError {
    CliError::new("store", EXIT_FAILURE, format!("{e:#}"))
}

fn read_value(args: &SetArgs, stdin: &mut dyn Read) -> Result<String, CliError> {
    let raw = match (&args.from_env, args.stdin) {
        (Some(var), false) => std::env::var(var)
            .map_err(|_| CliError::bad_args(format!("environment variable {var} is not set")))?,
        (None, true) => {
            let mut s = String::new();
            stdin
                .read_to_string(&mut s)
                .map_err(|e| CliError::new("input", EXIT_FAILURE, format!("reading stdin: {e}")))?;
            s
        }
        _ => {
            return Err(
                CliError::bad_args("give exactly one of --stdin or --from-env VAR")
                    .hint("the token is never accepted as an argument"),
            )
        }
    };
    let v = raw.trim();
    if v.is_empty() {
        return Err(CliError::bad_args("the token is empty"));
    }
    Ok(v.to_string())
}

pub fn set(ctx: &Ctx, args: &SetArgs, stdin: &mut dyn Read) -> Result<Value, CliError> {
    let key = target_key(&args.target)?;
    let value = read_value(args, stdin)?;
    let changed = ctx.store.get(&key).map_err(store_err)?.as_deref() != Some(value.as_str());
    if changed && !args.target.dry_run {
        ctx.store.set(&key, &value).map_err(store_err)?;
    }
    Ok(json!({"ok": true, "key": key, "store": ctx.store.kind(),
        "changed": changed, "dry_run": args.target.dry_run}))
}

/// Store a repo's token exactly as `token set` does (empty values refused). Returns whether it changed.
pub fn set_repo_token(ctx: &Ctx, repo: &str, value: &str) -> Result<bool, CliError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(CliError::bad_args("the token is empty"));
    }
    let key = auth::key_for(Some(repo));
    let changed = ctx.store.get(&key).map_err(store_err)?.as_deref() != Some(value);
    if changed {
        ctx.store.set(&key, value).map_err(store_err)?;
    }
    Ok(changed)
}

/// What the settings window shows for a repo's token; never the value.
/// `stored` means the repo's own entry exists; `effective_source` says what pools would actually use.
pub fn repo_token_status(ctx: &Ctx, repo: &str) -> Result<Value, CliError> {
    let key = auth::key_for(Some(repo));
    let stored = ctx.store.get(&key).map_err(store_err)?.is_some();
    let last = ctx.checks().get(&key).cloned();
    let provider = StoreProvider {
        store: ctx.store.as_ref(),
        env_token: ctx.env_token.clone(),
    };
    let source = provider
        .token(repo)
        .map_err(store_err)?
        .map(|t| t.source.as_str());
    Ok(json!({
        "status": if stored { "stored" } else { "missing" },
        "last_check": last.as_ref().map(|c| rfc3339(c.at)),
        "last_check_ok": last.map(|c| c.ok),
        "effective_source": source,
    }))
}

/// Seconds since the epoch as `YYYY-MM-DDTHH:MM:SSZ` (civil-from-days, no date crate needed).
fn rfc3339(secs: u64) -> String {
    let (days, rem) = ((secs / 86_400) as i64, secs % 86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

pub fn rm(ctx: &Ctx, args: &TargetArgs) -> Result<Value, CliError> {
    let key = target_key(args)?;
    let changed = if args.dry_run {
        ctx.store.get(&key).map_err(store_err)?.is_some()
    } else {
        let existed = ctx.store.delete(&key).map_err(store_err)?;
        let mut checks = ctx.checks();
        if checks.remove(&key).is_some() {
            ctx.save_checks(&checks).map_err(store_err)?;
        }
        existed
    };
    Ok(json!({"ok": true, "key": key, "store": ctx.store.kind(),
        "changed": changed, "dry_run": args.dry_run}))
}

pub fn status(ctx: &Ctx, repo: Option<&str>) -> Result<Value, CliError> {
    if let Some(r) = repo {
        validate_repo(r)?;
    }
    let checks = ctx.checks();
    let entry = |key: String| -> Result<Value, CliError> {
        let present = ctx.store.get(&key).map_err(store_err)?.is_some();
        let last = checks.get(&key).map(|c| json!({"ok": c.ok, "at": c.at}));
        Ok(json!({"key": key, "present": present, "last_check": last}))
    };
    let mut out = json!({
        "ok": true,
        "store": ctx.store.kind(),
        "default": entry(auth::key_for(None))?,
        "env": {"var": auth::ENV_VAR,
                "present": ctx.env_token.as_deref().is_some_and(|t| !t.trim().is_empty())},
    });
    if ctx.store.kind() == "file" {
        out["warning"] = json!(
            "no OS keyring available: tokens are kept in a user-only file in the config directory"
        );
    }
    if let Some(r) = repo {
        out["repo"] = entry(auth::key_for(Some(r)))?;
        let provider = StoreProvider {
            store: ctx.store.as_ref(),
            env_token: ctx.env_token.clone(),
        };
        out["effective_source"] = json!(provider
            .token(r)
            .map_err(store_err)?
            .map(|t| t.source.as_str()));
    }
    Ok(out)
}

pub async fn check(ctx: &Ctx, repo: &str, api_url: &str) -> Result<Value, CliError> {
    validate_repo(repo)?;
    let provider = StoreProvider {
        store: ctx.store.as_ref(),
        env_token: ctx.env_token.clone(),
    };
    let token = provider.token(repo).map_err(store_err)?.ok_or_else(|| {
        CliError::auth(format!("no token found for {repo}"))
            .hint("run `runpool token set <repo> --stdin` or `--default`, or set GITHUB_TOKEN")
    })?;
    let result = probe(api_url, repo, token.expose()).await;
    // Record under the key that actually supplied the token (env has none).
    let key = match token.source {
        Source::Repo => Some(auth::key_for(Some(repo))),
        Source::Default => Some(auth::key_for(None)),
        Source::Env => None,
    };
    if let Some(key) = key {
        let mut checks = ctx.checks();
        let at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        checks.insert(
            key,
            CheckResult {
                ok: result.is_ok(),
                at,
            },
        );
        ctx.save_checks(&checks).map_err(store_err)?;
    }
    result?;
    Ok(json!({"ok": true, "repo": repo, "source": token.source.as_str()}))
}

/// Administration access is what listing a repo's runners requires.
async fn probe(api_url: &str, repo: &str, token: &str) -> Result<(), CliError> {
    let net = |e: reqwest::Error| {
        // `without_url`: the error text must not carry anything token-shaped.
        CliError::new(
            "network",
            EXIT_FAILURE,
            format!("GitHub request failed: {}", e.without_url()),
        )
    };
    let http = reqwest::Client::builder()
        .user_agent(concat!("runpool/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(net)?;
    let url = format!(
        "{}/repos/{repo}/actions/runners?per_page=1",
        api_url.trim_end_matches('/')
    );
    let resp = http
        .get(url)
        .bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .await
        .map_err(net)?;
    match resp.status().as_u16() {
        200..=299 => Ok(()),
        401 => Err(CliError::auth("GitHub rejected the token (401)")
            .hint("the token is invalid or expired; store a new one with `runpool token set`")),
        403 | 404 => Err(CliError::auth(format!(
            "the token has no Administration access to {repo} ({})",
            resp.status().as_u16()
        ))
        .hint("grant the Fine-grained PAT `Administration: read and write` on this repo")),
        s => Err(CliError::new(
            "github",
            EXIT_FAILURE,
            format!("unexpected GitHub status {s}"),
        )),
    }
}

/// Entry point: returns the JSON payload and a human summary for printing.
pub async fn run(cmd: TokenCmd) -> Result<(Value, String), CliError> {
    // The keyring backends block; keep them off the async worker.
    let ctx = tokio::task::block_in_place(Ctx::from_env).map_err(store_err)?;
    let v = match cmd {
        TokenCmd::Set(a) => tokio::task::block_in_place(|| set(&ctx, &a, &mut std::io::stdin()))?,
        TokenCmd::Rm(a) => tokio::task::block_in_place(|| rm(&ctx, &a))?,
        TokenCmd::Status { repo } => tokio::task::block_in_place(|| status(&ctx, repo.as_deref()))?,
        TokenCmd::Check { repo, api_url } => check(&ctx, &repo, &api_url).await?,
    };
    let human = human_line(&v);
    Ok((v, human))
}

fn human_line(v: &Value) -> String {
    if let Some(c) = v.get("changed") {
        let verb = if v["dry_run"] == true {
            "would change"
        } else {
            "changed"
        };
        return format!(
            "{}: {} ({})",
            v["key"].as_str().unwrap_or(""),
            if *c == true { verb } else { "unchanged" },
            v["store"].as_str().unwrap_or("")
        );
    }
    if let Some(r) = v.get("repo").and_then(|r| r.as_str()) {
        if v.get("source").is_some() {
            return format!(
                "{r}: token ok (source: {})",
                v["source"].as_str().unwrap_or("")
            );
        }
    }
    let mut s = format!("store: {}", v["store"].as_str().unwrap_or(""));
    if let Some(w) = v["warning"].as_str() {
        s.push_str(&format!("\nwarning: {w}"));
    }
    for k in ["default", "repo"] {
        if v[k].is_object() {
            s.push_str(&format!(
                "\n{}: present={}",
                v[k]["key"].as_str().unwrap_or(""),
                v[k]["present"]
            ));
        }
    }
    s.push_str(&format!(
        "\n{}: present={}",
        auth::ENV_VAR,
        v["env"]["present"]
    ));
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::testing::MemoryStore;

    const SECRET: &str = "ghp_SECRETVALUE123";

    fn ctx(env: Option<&str>) -> (Ctx, tempfile::TempDir) {
        let d = tempfile::tempdir().unwrap();
        (
            Ctx {
                store: Box::new(MemoryStore::default()),
                dir: d.path().to_path_buf(),
                env_token: env.map(String::from),
            },
            d,
        )
    }

    fn set_args(repo: Option<&str>, dry: bool) -> SetArgs {
        SetArgs {
            target: TargetArgs {
                repo: repo.map(String::from),
                default: repo.is_none(),
                dry_run: dry,
            },
            stdin: true,
            from_env: None,
        }
    }

    fn do_set(c: &Ctx, repo: Option<&str>, dry: bool) -> Result<Value, CliError> {
        set(
            c,
            &set_args(repo, dry),
            &mut format!("{SECRET}\n").as_bytes(),
        )
    }

    #[test]
    fn set_is_idempotent_and_never_echoes_value() {
        let (c, _d) = ctx(None);
        let a = do_set(&c, Some("o/r"), false).unwrap();
        assert_eq!(a["changed"], true);
        let b = do_set(&c, Some("o/r"), false).unwrap();
        assert_eq!(b["changed"], false);
        assert!(!a.to_string().contains(SECRET) && !b.to_string().contains(SECRET));
        assert_eq!(c.store.get("runpool/o/r").unwrap().as_deref(), Some(SECRET));
    }

    #[test]
    fn dry_run_changes_nothing() {
        let (c, _d) = ctx(None);
        let v = do_set(&c, None, true).unwrap();
        assert_eq!(
            (v["changed"].clone(), v["dry_run"].clone()),
            (json!(true), json!(true))
        );
        assert!(c.store.get("runpool/default").unwrap().is_none());
        do_set(&c, None, false).unwrap();
        let a = TargetArgs {
            repo: None,
            default: true,
            dry_run: true,
        };
        assert_eq!(rm(&c, &a).unwrap()["changed"], true);
        assert!(c.store.get("runpool/default").unwrap().is_some());
    }

    #[test]
    fn rm_reports_change_then_noop() {
        let (c, _d) = ctx(None);
        do_set(&c, Some("o/r"), false).unwrap();
        let a = TargetArgs {
            repo: Some("o/r".into()),
            default: false,
            dry_run: false,
        };
        assert_eq!(rm(&c, &a).unwrap()["changed"], true);
        assert_eq!(rm(&c, &a).unwrap()["changed"], false);
    }

    #[test]
    fn bad_arguments_exit_2() {
        let (c, _d) = ctx(None);
        assert_eq!(do_set(&c, Some("not-a-repo"), false).unwrap_err().exit, 2);
        let none = SetArgs {
            target: set_args(None, false).target,
            stdin: false,
            from_env: None,
        };
        assert_eq!(set(&c, &none, &mut "".as_bytes()).unwrap_err().exit, 2);
        let empty = set(&c, &set_args(None, false), &mut "  \n".as_bytes());
        assert_eq!(empty.unwrap_err().exit, 2);
    }

    #[test]
    fn status_reports_presence_and_source_without_value() {
        let (c, _d) = ctx(Some("envsecret"));
        let v = status(&c, Some("o/r")).unwrap();
        assert_eq!(v["default"]["present"], false);
        assert_eq!(v["env"]["present"], true);
        assert_eq!(v["effective_source"], "env");
        do_set(&c, None, false).unwrap();
        do_set(&c, Some("o/r"), false).unwrap();
        let v = status(&c, Some("o/r")).unwrap();
        assert_eq!(v["effective_source"], "repo");
        assert_eq!(v["store"], "keyring");
        assert!(v.get("warning").is_none());
        let text = format!("{v}{}", human_line(&v));
        assert!(!text.contains(SECRET) && !text.contains("envsecret"));
    }

    #[test]
    fn rfc3339_formats_utc() {
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339(1_709_210_096), "2024-02-29T12:34:56Z");
    }

    #[test]
    fn status_warns_on_file_store() {
        let d = tempfile::tempdir().unwrap();
        let c = Ctx {
            store: Box::new(auth::FileStore::new(d.path())),
            dir: d.path().to_path_buf(),
            env_token: None,
        };
        assert_eq!(status(&c, None).unwrap()["store"], "file");
        assert!(status(&c, None).unwrap()["warning"].is_string());
    }

    /// One-shot mock GitHub: answers every request with `status`.
    async fn mock(status: u16) -> String {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            while let Ok((mut s, _)) = l.accept().await {
                let mut buf = [0u8; 4096];
                let _ = s.read(&mut buf).await;
                let seen = String::from_utf8_lossy(&buf).to_lowercase();
                // Only a request carrying the expected token succeeds.
                let st = if seen.contains(&format!("bearer {}", SECRET.to_lowercase())) {
                    status
                } else {
                    401
                };
                let body = "{}";
                let r = format!("HTTP/1.1 {st} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
                let _ = s.write_all(r.as_bytes()).await;
            }
        });
        format!("http://{addr}")
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn check_ok_records_result() {
        let (c, _d) = ctx(None);
        do_set(&c, None, false).unwrap();
        let url = mock(200).await;
        let v = check(&c, "o/r", &url).await.unwrap();
        assert_eq!(v["source"], "default");
        assert!(!v.to_string().contains(SECRET));
        let s = status(&c, Some("o/r")).unwrap();
        assert_eq!(s["default"]["last_check"]["ok"], true);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn check_failures_exit_4() {
        let (c, _d) = ctx(None);
        // No token anywhere.
        assert_eq!(
            check(&c, "o/r", "http://127.0.0.1:1")
                .await
                .unwrap_err()
                .exit,
            4
        );
        do_set(&c, Some("o/r"), false).unwrap();
        for st in [403, 404] {
            let url = mock(st).await;
            let e = check(&c, "o/r", &url).await.unwrap_err();
            assert_eq!(e.exit, 4, "status {st}");
            assert!(!e.to_json().to_string().contains(SECRET));
        }
        let s = status(&c, Some("o/r")).unwrap();
        assert_eq!(s["repo"]["last_check"]["ok"], false);
        // Unrelated server error is a plain failure.
        let url = mock(500).await;
        assert_eq!(check(&c, "o/r", &url).await.unwrap_err().exit, 1);
    }
}
