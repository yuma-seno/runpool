//! `runpool status`, `logs` and `doctor`. The resident process and the container engine are
//! reached through traits so tests can stand in for them.

use crate::auth::{CredentialStore, StoreProvider, TokenProvider};
use crate::config::{Config, RepoConfig};
use crate::daemon_client::{ClientError, DaemonClient, Stopped};
use crate::output::{CliError, Outcome, EXIT_BAD_ARGS, EXIT_FAILURE};
use crate::state::{self, StateFile};
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub trait Resident {
    async fn get(&self, path: &str) -> Result<Value, ClientError>;
}

impl Resident for DaemonClient {
    async fn get(&self, path: &str) -> Result<Value, ClientError> {
        DaemonClient::get(self, path).await
    }
}

pub trait EngineProbe {
    /// The engine that `engine` (auto|docker|podman) resolves to.
    async fn detect(&self, pref: &str) -> Result<crate::engine::Engine, String>;
    async fn running(&self, bin: &str) -> Result<(), String>;
    async fn has_image(&self, bin: &str, image: &str) -> bool;
    /// Whether the cache server container of pool `pool` is running.
    async fn cache_running(&self, bin: &str, pool: &str) -> bool;
}

pub struct RealEngine;

impl RealEngine {
    async fn succeeds(bin: &str, args: &[&str]) -> Result<(), String> {
        let run = crate::proc::tokio_command(bin).args(args).status();
        match tokio::time::timeout(std::time::Duration::from_secs(15), run).await {
            Ok(Ok(s)) if s.success() => Ok(()),
            Ok(Ok(s)) => Err(format!("`{bin} {}` exited with {s}", args.join(" "))),
            Ok(Err(e)) => Err(e.to_string()),
            Err(_) => Err(format!("`{bin} {}` timed out", args.join(" "))),
        }
    }
}

impl EngineProbe for RealEngine {
    async fn detect(&self, pref: &str) -> Result<crate::engine::Engine, String> {
        crate::engine::Engine::detect(pref)
            .await
            .map_err(|e| e.to_string())
    }
    async fn running(&self, bin: &str) -> Result<(), String> {
        Self::succeeds(bin, &["info"]).await
    }
    async fn has_image(&self, bin: &str, image: &str) -> bool {
        Self::succeeds(bin, &["image", "inspect", image])
            .await
            .is_ok()
    }
    async fn cache_running(&self, bin: &str, pool: &str) -> bool {
        crate::cache::running(bin, pool).await
    }
}

pub fn client_err(e: ClientError) -> CliError {
    match e {
        ClientError::NotRunning => not_running(),
        ClientError::Unauthorized => CliError::auth(e.to_string())
            .hint("the key file is stale: restart the resident process"),
        e => CliError::new("resident", EXIT_FAILURE, e.to_string()),
    }
}

/// `runpool stop`: drain the resident process like the first Ctrl+C; when it has not exited
/// after `timeout`, force it like the second.
pub async fn stop(client: &DaemonClient, timeout: Duration) -> Result<Outcome, CliError> {
    let shutdown = match client.stop(timeout, true).await {
        Stopped::Drained => "drained",
        Stopped::Forced => "forced",
        Stopped::Alive => {
            return Err(CliError::new(
                "stop_failed",
                EXIT_FAILURE,
                "the resident process did not exit",
            )
            .hint("see `runpool logs`; stop it by its pid (`runpool status`) as a last resort"))
        }
    };
    Ok(Outcome::ok(
        json!({"ok": true, "shutdown": shutdown}),
        format!("resident process stopped ({shutdown})"),
    ))
}

pub fn not_running() -> CliError {
    CliError::not_found("the runpool resident process is not running")
        .hint("start it with `runpool` (no subcommand)")
}

/// Load the config for a command, telling a missing file (1) from an invalid one (2).
pub fn load_config(path: &Path) -> Result<Config, CliError> {
    if !path.exists() {
        return Err(CliError::new(
            "no_config",
            EXIT_FAILURE,
            format!("no configuration at {}", path.display()),
        )
        .hint("create one with `runpool init`, or pass --config"));
    }
    Config::load(path).map_err(|e| {
        CliError::new("invalid_config", EXIT_BAD_ARGS, format!("{e:#}"))
            .hint("fix the file; `runpool config validate` re-checks it")
    })
}

// ---------------------------------------------------------------- status

pub async fn status<R: Resident>(
    resident: Option<&R>,
    config_path: &Path,
    repo: Option<&str>,
) -> Result<Outcome, CliError> {
    let live = match resident {
        Some(r) => match r.get("/v1/health").await {
            Ok(h) => Some((h, r.get("/v1/repos").await.map_err(client_err)?)),
            Err(ClientError::NotRunning) => None,
            Err(e) => return Err(client_err(e)),
        },
        None => None,
    };
    let Some((health, repos)) = live else {
        return offline_status(config_path, repo);
    };
    let mut repos = repos["repos"].as_array().cloned().unwrap_or_default();
    filter_repos(&mut repos, repo, "id")?;
    let mut human = format!(
        "runpool {} running | pid {} | up {}s\n",
        health["version"].as_str().unwrap_or("?"),
        health["pid"],
        health["uptime_secs"]
    );
    for w in health["warnings"].as_array().into_iter().flatten() {
        let _ = writeln!(human, "warning: {}", w.as_str().unwrap_or(""));
    }
    for r in &repos {
        let _ = write!(
            human,
            "{} [{}] {} slots, image {}",
            r["id"].as_str().unwrap_or("?"),
            r["state"].as_str().unwrap_or("?"),
            r["size"],
            r["image"].as_str().unwrap_or("?")
        );
        if let Some(e) = r["error"].as_str() {
            let _ = write!(human, " - ERR {e}");
        }
        match r["cache"].as_str() {
            Some("up") => human.push_str(" | cache up"),
            Some(_) => human.push_str(" | cache DOWN"),
            None => {}
        }
        if let Ok(slots) = serde_json::from_value::<Vec<state::SlotInfo>>(r["slots"].clone()) {
            if cache_redirect_missing(&slots) {
                human.push_str(" | cache NOT REACHABLE by runners (runner has no ACTIONS_RESULTS_URL to redirect)");
            }
        }
        human.push('\n');
        if let Ok(slots) = serde_json::from_value::<Vec<state::SlotInfo>>(r["slots"].clone()) {
            human.push_str(&slot_table(&slots, state::now_secs()));
        }
    }
    let resident = json!({
        "running": true,
        "version": health["version"],
        "pid": health["pid"],
        "uptime_secs": health["uptime_secs"],
        "warnings": health["warnings"],
    });
    Ok(Outcome::ok(
        json!({"resident": resident, "repos": repos}),
        human.trim_end(),
    ))
}

/// Keep the entries whose `key` equals `wanted`; asking for one that is absent is exit 3.
fn filter_repos(repos: &mut Vec<Value>, wanted: Option<&str>, key: &str) -> Result<(), CliError> {
    let Some(id) = wanted else { return Ok(()) };
    repos.retain(|r| r[key] == id);
    if repos.is_empty() {
        return Err(CliError::not_found(format!("no repo {id:?} is configured"))
            .hint("`runpool status` lists the configured repos"));
    }
    Ok(())
}

/// Without the resident process only the configuration and the foreground `up` state file
/// can be reported.
fn offline_status(config_path: &Path, repo: Option<&str>) -> Result<Outcome, CliError> {
    let cfg = load_config(config_path)?;
    let mut repos: Vec<Value> = cfg
        .repos
        .iter()
        .map(|r| {
            json!({
                "id": r.display_name(),
                "kind": if r.org.is_some() { "org" } else { "repo" },
                "enabled": r.enabled,
                "size": r.size,
                "image": r.image,
                "labels": r.labels,
                "state": null,
            })
        })
        .collect();
    filter_repos(&mut repos, repo, "id")?;
    let st = cfg.state_file.as_deref().and_then(|p| state::read(p).ok());
    let mut human = String::from("runpool resident process: not running\n");
    match &st {
        Some(st) => human.push_str(&state_text(st)),
        None => {
            for r in &repos {
                let _ = writeln!(
                    human,
                    "{} (enabled: {}, {} slots)",
                    r["id"].as_str().unwrap_or("?"),
                    r["enabled"],
                    r["size"]
                );
            }
        }
    }
    Ok(Outcome::ok(
        json!({"resident": {"running": false}, "repos": repos, "state": st}),
        human.trim_end(),
    ))
}

/// The `runpool up` state file, as `status` has always printed it.
fn state_text(st: &StateFile) -> String {
    let now = state::now_secs();
    let age = now.saturating_sub(st.updated_at);
    let mut s = format!(
        "runpool pid {} | {} | {} | {}\nuptime: {}s\n",
        st.pid,
        st.engine,
        st.image,
        if age <= state::STALE_SECS {
            "running".to_string()
        } else {
            format!("NOT RUNNING (last update {age}s ago)")
        },
        now.saturating_sub(st.started_at)
    );
    s.push_str(&slot_table(&st.slots, now));
    s
}

fn slot_table(slots: &[state::SlotInfo], now: u64) -> String {
    let mut s = format!(
        "{:<5} {:<12} {:<7} {:<6} {:<5} runner / last error\n",
        "slot", "phase", "for", "jobs", "fails"
    );
    for sl in slots {
        let tail = match (&sl.last_error, &sl.runner_name) {
            (Some(e), _) => format!("ERR {e}"),
            (None, Some(n)) => n.clone(),
            _ => "-".into(),
        };
        let _ = writeln!(
            s,
            "{:<5} {:<12} {:<7} {:<6} {:<5} {}",
            sl.slot,
            sl.phase,
            format!("{}s", now.saturating_sub(sl.since)),
            sl.completed_jobs,
            sl.consecutive_failures,
            tail
        );
    }
    s
}

// ---------------------------------------------------------------- logs

/// The resident process has one log for all pools, so `repo` keeps the lines that mention it.
pub fn keep_lines(lines: &mut Vec<String>, repo: Option<&str>) {
    if let Some(r) = repo {
        lines.retain(|l| l.contains(r));
    }
}

pub async fn logs<R: Resident>(
    resident: Option<&R>,
    repo: Option<&str>,
    tail: usize,
) -> Result<Outcome, CliError> {
    let r = resident.ok_or_else(not_running)?;
    let v = r
        .get(&format!("/v1/logs?tail={tail}"))
        .await
        .map_err(client_err)?;
    let mut lines: Vec<String> = serde_json::from_value(v["lines"].clone()).unwrap_or_default();
    keep_lines(&mut lines, repo);
    let human = lines.join("\n");
    Ok(Outcome::ok(json!({"lines": lines}), human))
}

// ---------------------------------------------------------------- doctor

pub struct DoctorEnv<'a, R, E> {
    pub config_path: PathBuf,
    pub resident: Option<R>,
    pub engine: E,
    pub store: &'a dyn CredentialStore,
    pub env_token: Option<String>,
    /// Holds `tokens.json` when the file store is in use.
    #[allow(dead_code)]
    pub config_dir: PathBuf,
    #[allow(dead_code)]
    pub key_path: PathBuf,
    /// The executable the logon entry launches; `None` when none is registered.
    pub registered_exe: Option<PathBuf>,
    /// The binary running this `doctor`.
    pub running_exe: Option<PathBuf>,
    /// What the resident process wrote about its tray (`tray: …` or `headless: <reason>`);
    /// `None` when it has none (not running, no `gui` build, or `--headless`).
    pub tray_note: Option<String>,
}

fn check(name: &str, ok: bool, detail: impl Into<String>, hint: impl Into<String>) -> Value {
    json!({"name": name, "ok": ok, "detail": detail.into(), "hint": if ok { String::new() } else { hint.into() }})
}

/// Whether a runner of the pool started with no `ACTIONS_RESULTS_URL` to redirect, which leaves
/// `actions/cache` unable to reach the pool's cache server while jobs carry on without it.
fn cache_redirect_missing(slots: &[state::SlotInfo]) -> bool {
    slots.iter().any(|s| s.results_url_replaced == Some(0))
}

/// The slots the resident process reports for `id`; empty when it cannot be asked.
async fn resident_slots<R: Resident>(resident: &R, id: &str) -> Vec<state::SlotInfo> {
    let Ok(list) = resident.get("/v1/repos").await else {
        return vec![];
    };
    let Some(repo) = list["repos"]
        .as_array()
        .and_then(|a| a.iter().find(|r| r["id"] == id))
    else {
        return vec![];
    };
    serde_json::from_value(repo["slots"].clone()).unwrap_or_default()
}

/// The error the resident process recorded when it could not start `id`'s pool (an image build
/// failure is one), or `None` when it is running, or the resident cannot be asked.
async fn failed_pool_error<R: Resident>(resident: &R, id: &str) -> Option<String> {
    let list = resident.get("/v1/repos").await.ok()?;
    let repo = list["repos"].as_array()?.iter().find(|r| r["id"] == id)?;
    if repo["state"] != "failed" {
        return None;
    }
    repo["error"].as_str().map(str::to_string)
}

pub async fn doctor<R: Resident, E: EngineProbe>(env: &DoctorEnv<'_, R, E>) -> Outcome {
    let mut checks = vec![];

    let cfg = load_config(&env.config_path);
    match &cfg {
        Ok(c) => checks.push(check(
            "config",
            true,
            format!("{} ({} repos)", env.config_path.display(), c.repos.len()),
            "",
        )),
        Err(e) => checks.push(check(
            "config",
            false,
            e.message.clone(),
            e.hint.clone().unwrap_or_default(),
        )),
    }
    let repos: Vec<&RepoConfig> = cfg
        .as_ref()
        .map(|c| c.repos.iter().filter(|r| r.enabled).collect())
        .unwrap_or_default();
    let pref = cfg.as_ref().map(|c| c.engine.as_str()).unwrap_or("auto");

    let detected = env.engine.detect(pref).await;
    let engine = detected.as_ref().ok().cloned();
    let bin = match detected.map(|e| e.bin().to_string()) {
        Ok(bin) => {
            checks.push(check("engine", true, format!("found `{bin}`"), ""));
            Some(bin)
        }
        Err(e) => {
            checks.push(check(
                "engine",
                false,
                e,
                "install rootless Podman (Docker needs isolation = \"custom\"), or set `engine`",
            ));
            None
        }
    };
    if let Some(bin) = &bin {
        match env.engine.running(bin).await {
            Ok(()) => checks.push(check(
                "engine_running",
                true,
                format!("`{bin}` answers"),
                "",
            )),
            Err(e) => checks.push(check(
                "engine_running",
                false,
                e,
                format!("start the {bin} service/daemon (Docker Desktop, `systemctl start {bin}`)"),
            )),
        }
    }

    checks.push(match &env.resident {
        None => check(
            "resident",
            false,
            "not running (no endpoint/key file)",
            "start it with `runpool` (no subcommand)",
        ),
        Some(r) => match r.get("/v1/health").await {
            Ok(h) => check(
                "resident",
                true,
                format!("version {}, pid {}", h["version"], h["pid"]),
                "",
            ),
            Err(e) => check(
                "resident",
                false,
                e.to_string(),
                "restart the resident process (stale endpoint or key file)",
            ),
        },
    });

    if let (Some(_), Some(note)) = (&env.resident, &env.tray_note) {
        let note = note.trim();
        match note.strip_prefix("headless: ") {
            Some(reason) => checks.push(check(
                "tray",
                false,
                format!("no tray icon, running headless: {reason}"),
                "install a tray host (GNOME: the AppIndicator extension) and restart runpool; \
                 everything still works through the CLI",
            )),
            None => checks.push(check("tray", true, note, "")),
        }
    }

    let provider = StoreProvider {
        store: env.store,
        env_token: env.env_token.clone(),
    };
    for r in &repos {
        let id = r.display_name();
        let name = format!("token:{id}");
        checks.push(match provider.token(&id) {
            Ok(Some(t)) => check(&name, true, format!("source: {}", t.source.as_str()), ""),
            Ok(None) => check(
                &name,
                false,
                "no token found",
                format!(
                    "run `runpool token set {id} --stdin` (or `--default`), or export GITHUB_TOKEN"
                ),
            ),
            Err(e) => check(
                &name,
                false,
                format!("{e:#}"),
                "check the credential store (`runpool token status`)",
            ),
        });
    }

    for r in &repos {
        let checked = match &engine {
            Some(e) => crate::isolation::check_engine(r, e),
            None => crate::isolation::check_config(pref, r),
        };
        let (ok, detail) = match checked {
            Ok(()) if r.is_strict() => (true, "strict".to_string()),
            Ok(()) => (true, "custom".to_string()),
            Err(e) => (false, format!("{e:#}")),
        };
        let name = format!("isolation:{}", r.display_name());
        checks.push(check(&name, ok, detail, "apply a fix named above"));
    }

    checks.push(permissions(env));

    if let Some(reg) = &env.registered_exe {
        let problem = crate::service::registration_problem(reg, env.running_exe.as_deref());
        checks.push(check(
            "service_exe",
            problem.is_none(),
            problem.clone().unwrap_or_else(|| reg.display().to_string()),
            "re-run `runpool service install` from the installed binary",
        ));
    }

    for r in &repos {
        let name = format!("image:{}", r.display_name());
        if let Some(df) = &r.dockerfile {
            let build_error = match &env.resident {
                Some(res) => failed_pool_error(res, &r.display_name()).await,
                None => None,
            };
            let (ok, detail) = if !df.is_file() {
                (false, format!("Dockerfile {} not found", df.display()))
            } else if let Some(e) = build_error {
                (false, format!("pool failed to start: {e}"))
            } else {
                (
                    true,
                    format!("built from {} when the pool starts", df.display()),
                )
            };
            checks.push(check(
                &name,
                ok,
                detail,
                "fix the Dockerfile or `dockerfile` in the repo's configuration, then reload",
            ));
        } else if let Some(bin) = &bin {
            let ok = env.engine.has_image(bin, &r.image).await;
            checks.push(check(
                &name,
                ok,
                if ok {
                    format!("{} is present", r.image)
                } else {
                    format!("{} is not present locally", r.image)
                },
                format!("run `{bin} pull {}`", r.image),
            ));
        } else {
            checks.push(check(
                &name,
                false,
                "cannot check without a container engine",
                "fix the `engine` check first",
            ));
        }
    }

    for r in repos.iter().filter(|r| crate::cache::enabled(r).is_some()) {
        let id = r.display_name();
        let up = match &bin {
            Some(bin) => env.engine.cache_running(bin, &id).await,
            None => false,
        };
        checks.push(check(
            &format!("cache:{id}"),
            up,
            if up { "running" } else { "not running" },
            "the cache server starts with the pool: start `runpool` (or reload it), then see `docker logs` of the container",
        ));
        // Runners report at start how many cache addresses they redirected; none yet is no check.
        if let Some(res) = &env.resident {
            let slots = resident_slots(res, &id).await;
            if slots.iter().any(|s| s.results_url_replaced.is_some()) {
                let missing = cache_redirect_missing(&slots);
                checks.push(check(
                    &format!("cache-redirect:{id}"),
                    !missing,
                    if missing {
                        "a runner found no ACTIONS_RESULTS_URL to redirect: actions/cache cannot reach the cache server"
                    } else {
                        "runners redirect actions/cache to the cache server"
                    },
                    "the runner no longer contains the string runpool replaces: check the runner version in the image, and see the job log warning",
                ));
            }
        }
    }

    let all_ok = checks.iter().all(|c| c["ok"] == true);
    let mut human = String::new();
    for c in &checks {
        let _ = writeln!(
            human,
            "[{}] {}: {}",
            if c["ok"] == true { " ok " } else { "FAIL" },
            c["name"].as_str().unwrap_or(""),
            c["detail"].as_str().unwrap_or("")
        );
        if let Some(h) = c["hint"].as_str().filter(|h| !h.is_empty()) {
            let _ = writeln!(human, "       hint: {h}");
        }
    }
    Outcome {
        value: json!({"ok": all_ok, "checks": checks}),
        human: human.trim_end().to_string(),
        exit: if all_ok { 0 } else { EXIT_FAILURE },
    }
}

/// Secrets (API key, token file) must be user-only; the config must not be writable by others.
fn permissions<R, E>(env: &DoctorEnv<'_, R, E>) -> Value {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let files = [
            (&env.key_path, 0o077, "chmod 600"),
            (&env.config_dir.join("tokens.json"), 0o077, "chmod 600"),
            (&env.config_path, 0o022, "chmod go-w"),
        ];
        let mut seen = vec![];
        let mut bad = vec![];
        for (p, forbidden, fix) in files {
            if let Ok(m) = std::fs::metadata(p) {
                let mode = m.permissions().mode() & 0o777;
                seen.push(p.display().to_string());
                if mode & forbidden != 0 {
                    bad.push(format!(
                        "{} is {mode:o}; `{fix} {}`",
                        p.display(),
                        p.display()
                    ));
                }
            }
        }
        if bad.is_empty() {
            check(
                "file_permissions",
                true,
                format!("{} file(s) checked", seen.len()),
                "",
            )
        } else {
            check(
                "file_permissions",
                false,
                bad.join("; "),
                "restrict the files named above",
            )
        }
    }
    #[cfg(not(unix))]
    {
        let _ = env;
        check("file_permissions", true, "not checked on this platform", "")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::testing::MemoryStore;
    use std::collections::HashMap;

    struct Fake {
        unauthorized: bool,
    }
    impl Resident for Fake {
        async fn get(&self, path: &str) -> Result<Value, ClientError> {
            if self.unauthorized {
                return Err(ClientError::Unauthorized);
            }
            Ok(match path.split('?').next().unwrap() {
                "/v1/health" => {
                    json!({"ok": true, "version": "9.9", "pid": 42, "uptime_secs": 7, "warnings": []})
                }
                "/v1/repos" => json!({"repos": [
                    {"id": "a/b", "kind": "repo", "enabled": true, "size": 1, "image": "img",
                     "labels": [], "state": "running", "error": null, "slots": []},
                    {"id": "c/d", "kind": "repo", "enabled": false, "size": 2, "image": "img",
                     "labels": [], "state": "disabled", "error": null, "slots": []}]}),
                "/v1/logs" => json!({"lines": ["1 INFO pool a/b starting", "2 INFO other"]}),
                p => panic!("unexpected {p}"),
            })
        }
    }

    struct FakeEngine {
        present: bool,
        running: bool,
        image: bool,
        cache: bool,
        rootless: Option<bool>,
    }
    impl EngineProbe for FakeEngine {
        async fn detect(&self, _: &str) -> Result<crate::engine::Engine, String> {
            if self.present {
                Ok(crate::engine::Engine::fake("podman", self.rootless))
            } else {
                Err("no container engine found".into())
            }
        }
        async fn running(&self, _: &str) -> Result<(), String> {
            if self.running {
                Ok(())
            } else {
                Err("cannot connect to the daemon".into())
            }
        }
        async fn has_image(&self, _: &str, _: &str) -> bool {
            self.image
        }
        async fn cache_running(&self, _: &str, _: &str) -> bool {
            self.cache
        }
    }

    const CFG: &str = "[[repo]]\nrepo = \"a/b\"\nimage = \"img\"\n";

    fn tmp_cfg(text: &str) -> (tempfile::TempDir, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("config.toml");
        std::fs::write(&p, text).unwrap();
        (d, p)
    }

    #[tokio::test]
    async fn status_json_from_resident() {
        let (_d, p) = tmp_cfg(CFG);
        let o = status(
            Some(&Fake {
                unauthorized: false,
            }),
            &p,
            None,
        )
        .await
        .unwrap();
        assert_eq!(o.exit, 0);
        assert_eq!(o.value["resident"]["running"], true);
        assert_eq!(o.value["resident"]["pid"], 42);
        assert_eq!(o.value["repos"].as_array().unwrap().len(), 2);
        assert!(o.human.contains("a/b [running]"), "{}", o.human);
    }

    #[tokio::test]
    async fn status_repo_filter_and_not_found() {
        let (_d, p) = tmp_cfg(CFG);
        let f = Fake {
            unauthorized: false,
        };
        let o = status(Some(&f), &p, Some("c/d")).await.unwrap();
        assert_eq!(o.value["repos"][0]["id"], "c/d");
        let e = status(Some(&f), &p, Some("x/y")).await.err().unwrap();
        assert_eq!((e.code, e.exit), ("not_found", 3));
    }

    #[tokio::test]
    async fn status_unauthorized_is_exit_4() {
        let (_d, p) = tmp_cfg(CFG);
        let e = status(Some(&Fake { unauthorized: true }), &p, None)
            .await
            .err()
            .unwrap();
        assert_eq!(e.exit, 4);
    }

    #[tokio::test]
    async fn status_without_resident_reports_config() {
        let (_d, p) = tmp_cfg(CFG);
        let o = status::<Fake>(None, &p, None).await.unwrap();
        assert_eq!(o.exit, 0);
        assert_eq!(o.value["resident"]["running"], false);
        assert_eq!(o.value["repos"][0]["id"], "a/b");
        assert!(o.value["state"].is_null());
        assert!(o.human.contains("not running"));
    }

    #[tokio::test]
    async fn status_without_resident_shows_up_state_file() {
        let (d, p) = tmp_cfg(CFG);
        let sp = d.path().join("runpool.state.json");
        state::State::new(sp, 1, "docker", "img");
        let o = status::<Fake>(None, &p, None).await.unwrap();
        assert_eq!(o.value["state"]["engine"], "docker");
        assert!(o.human.contains("runpool pid"), "{}", o.human);
    }

    #[tokio::test]
    async fn status_without_config_is_exit_1() {
        let d = tempfile::tempdir().unwrap();
        let e = status::<Fake>(None, &d.path().join("none.toml"), None)
            .await
            .err()
            .unwrap();
        assert_eq!((e.code, e.exit), ("no_config", 1));
    }

    #[tokio::test]
    async fn logs_tail_filter_and_not_running() {
        let f = Fake {
            unauthorized: false,
        };
        let o = logs(Some(&f), None, 10).await.unwrap();
        assert_eq!(o.value["lines"].as_array().unwrap().len(), 2);
        let o = logs(Some(&f), Some("a/b"), 10).await.unwrap();
        assert_eq!(o.value["lines"], json!(["1 INFO pool a/b starting"]));
        let e = logs::<Fake>(None, None, 10).await.err().unwrap();
        assert_eq!((e.code, e.exit), ("not_found", 3));
    }

    fn env<'a>(
        store: &'a MemoryStore,
        dir: &Path,
        cfg: PathBuf,
        up: bool,
        engine: FakeEngine,
    ) -> DoctorEnv<'a, Fake, FakeEngine> {
        DoctorEnv {
            config_path: cfg,
            resident: up.then_some(Fake {
                unauthorized: false,
            }),
            engine,
            store,
            env_token: None,
            config_dir: dir.to_path_buf(),
            key_path: dir.join("api.key"),
            registered_exe: None,
            running_exe: None,
            tray_note: None,
        }
    }

    fn good_engine() -> FakeEngine {
        FakeEngine {
            present: true,
            running: true,
            image: true,
            cache: true,
            rootless: Some(true),
        }
    }

    /// A resident whose pool for `a/b` could not start because the image build failed.
    struct BuildFailed;
    impl Resident for BuildFailed {
        async fn get(&self, path: &str) -> Result<Value, ClientError> {
            Ok(match path {
                "/v1/health" => json!({"version": "9.9", "pid": 42}),
                "/v1/repos" => json!({"repos": [{"id": "a/b", "state": "failed",
                    "error": "docker build failed: step 3"}]}),
                p => panic!("unexpected {p}"),
            })
        }
    }

    #[tokio::test]
    async fn doctor_says_why_a_strict_repo_cannot_run_on_this_engine() {
        let (dir, cfg) = tmp_cfg(CFG);
        let store = MemoryStore::default();
        let engine = FakeEngine {
            rootless: Some(false),
            ..good_engine()
        };
        let o = doctor(&env(&store, dir.path(), cfg, false, engine)).await;
        let c = o.value["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "isolation:a/b")
            .expect("an isolation check");
        assert_eq!(c["ok"], false);
        assert!(c["detail"].as_str().unwrap().contains("rootful"), "{c}");
    }

    #[tokio::test]
    async fn doctor_surfaces_a_failed_image_build() {
        let dir = tempfile::tempdir().unwrap();
        let df = dir.path().join("Dockerfile");
        std::fs::write(&df, "FROM scratch\n").unwrap();
        let cfg = dir.path().join("config.toml");
        std::fs::write(
            &cfg,
            format!(
                "[[repo]]\nrepo = \"a/b\"\ndockerfile = {:?}\n",
                df.to_str().unwrap()
            ),
        )
        .unwrap();
        let store = MemoryStore::default();
        let e = DoctorEnv {
            config_path: cfg,
            resident: Some(BuildFailed),
            engine: good_engine(),
            store: &store,
            env_token: None,
            config_dir: dir.path().to_path_buf(),
            key_path: dir.path().join("api.key"),
            registered_exe: None,
            running_exe: None,
            tray_note: None,
        };
        let o = doctor(&e).await;
        let image = o.value["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "image:a/b")
            .unwrap();
        assert_eq!(image["ok"], false);
        assert!(image["detail"]
            .as_str()
            .unwrap()
            .contains("docker build failed: step 3"));
    }

    /// A resident whose runners of `a/b` report `replaced` redirected cache addresses.
    struct Redirect {
        replaced: u32,
    }
    impl Resident for Redirect {
        async fn get(&self, path: &str) -> Result<Value, ClientError> {
            Ok(match path {
                "/v1/health" => {
                    json!({"version": "9.9", "pid": 42, "uptime_secs": 7, "warnings": []})
                }
                "/v1/repos" => json!({"repos": [{"id": "a/b", "kind": "repo", "enabled": true,
                    "size": 1, "image": "img", "labels": [], "state": "running", "error": null,
                    "cache": "up", "slots": [{"slot": 0, "phase": "running", "runner_name": null,
                    "runner_id": null, "since": 0, "consecutive_failures": 0, "completed_jobs": 0,
                    "last_error": null, "results_url_replaced": self.replaced}]}]}),
                p => panic!("unexpected {p}"),
            })
        }
    }

    async fn doctor_with_redirect(replaced: u32) -> Outcome {
        let (d, p) = tmp_cfg(&format!("{CFG}[repo.cache]\nimage = \"srv\"\n"));
        let store = MemoryStore::default();
        let e = DoctorEnv {
            config_path: p,
            resident: Some(Redirect { replaced }),
            engine: good_engine(),
            store: &store,
            env_token: None,
            config_dir: d.path().to_path_buf(),
            key_path: d.path().join("api.key"),
            registered_exe: None,
            running_exe: None,
            tray_note: None,
        };
        doctor(&e).await
    }

    fn redirect_check(o: &Outcome) -> Value {
        o.value["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "cache-redirect:a/b")
            .cloned()
            .expect("a cache-redirect check")
    }

    #[tokio::test]
    async fn doctor_fails_when_a_runner_replaced_no_results_url() {
        let o = doctor_with_redirect(0).await;
        let c = redirect_check(&o);
        assert_eq!(c["ok"], false);
        assert!(c["detail"]
            .as_str()
            .unwrap()
            .contains("ACTIONS_RESULTS_URL"));
        assert_eq!(o.exit, 1);
    }

    #[tokio::test]
    async fn doctor_passes_when_runners_replaced_the_results_url() {
        assert_eq!(redirect_check(&doctor_with_redirect(1).await)["ok"], true);
    }

    #[tokio::test]
    async fn status_shows_a_runner_that_replaced_no_results_url() {
        let (_d, p) = tmp_cfg(CFG);
        let o = status(Some(&Redirect { replaced: 0 }), &p, None)
            .await
            .unwrap();
        assert!(o.human.contains("cache NOT REACHABLE"), "{}", o.human);
        let o = status(Some(&Redirect { replaced: 2 }), &p, None)
            .await
            .unwrap();
        assert!(!o.human.contains("NOT REACHABLE"), "{}", o.human);
    }

    #[tokio::test]
    async fn doctor_shows_a_stopped_cache_server_and_exits_1() {
        let cfg = format!("{CFG}[repo.cache]\nimage = \"srv\"\n");
        let (d, p) = tmp_cfg(&cfg);
        let store = MemoryStore::default();
        let mut engine = good_engine();
        engine.cache = false;
        let o = doctor(&env(&store, d.path(), p, true, engine)).await;
        let c = o.value["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "cache:a/b")
            .expect("a cache check");
        assert_eq!(c["ok"], false);
        assert_eq!(c["detail"], "not running");
        assert!(!c["hint"].as_str().unwrap().is_empty());
        assert_eq!(o.exit, 1);
    }

    #[tokio::test]
    async fn doctor_passes_a_running_cache_server_and_skips_pools_without_one() {
        let (d, p) = tmp_cfg(&format!("{CFG}[repo.cache]\nimage = \"srv\"\n"));
        let store = MemoryStore::default();
        let o = doctor(&env(&store, d.path(), p, true, good_engine())).await;
        let c = o.value["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "cache:a/b")
            .unwrap()
            .clone();
        assert_eq!(c["ok"], true);
        let (d, p) = tmp_cfg(CFG);
        let o = doctor(&env(&store, d.path(), p, true, good_engine())).await;
        assert!(!o.value.to_string().contains("cache:"));
    }

    #[tokio::test]
    async fn doctor_all_ok() {
        let (d, p) = tmp_cfg(CFG);
        let store = MemoryStore::default();
        store
            .set(&crate::auth::key_for(None), "secret-value")
            .unwrap();
        let o = doctor(&env(&store, d.path(), p, true, good_engine())).await;
        assert_eq!(o.exit, 0, "{}", o.human);
        assert_eq!(o.value["ok"], true);
        for c in o.value["checks"].as_array().unwrap() {
            for k in ["name", "ok", "detail", "hint"] {
                assert!(c.get(k).is_some(), "{c}");
            }
        }
        assert!(!o.value.to_string().contains("secret-value"));
    }

    #[tokio::test]
    async fn doctor_says_when_the_resident_process_has_no_tray() {
        let (d, p) = tmp_cfg(CFG);
        let store = MemoryStore::default();
        store
            .set(&crate::auth::key_for(None), "secret-value")
            .unwrap();
        let mut e = env(&store, d.path(), p, true, good_engine());
        e.tray_note = Some("headless: no tray host on the session bus\n".into());
        let o = doctor(&e).await;
        let tray = o.value["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "tray")
            .expect("a tray check");
        assert_eq!(tray["ok"], false);
        assert!(tray["detail"].as_str().unwrap().contains("no tray host"));
        assert_eq!(o.exit, 1);

        e.tray_note = Some("tray: shown".into());
        let o = doctor(&e).await;
        assert_eq!(o.exit, 0, "{}", o.human);
    }

    #[tokio::test]
    async fn doctor_reports_every_failure_and_exits_1() {
        let (d, p) = tmp_cfg(CFG);
        let store = MemoryStore::default();
        let engine = FakeEngine {
            present: true,
            running: false,
            image: false,
            cache: true,
            rootless: Some(true),
        };
        let o = doctor(&env(&store, d.path(), p, false, engine)).await;
        assert_eq!(o.exit, 1);
        let failed: Vec<&str> = o.value["checks"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c["ok"] == false)
            .map(|c| c["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            failed,
            ["engine_running", "resident", "token:a/b", "image:a/b"]
        );
        let hint = |n: &str| {
            o.value["checks"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["name"] == n)
                .unwrap()["hint"]
                .as_str()
                .unwrap()
                .to_string()
        };
        assert!(hint("token:a/b").contains("runpool token set a/b"));
        assert!(hint("image:a/b").contains("pull img"));
    }

    #[tokio::test]
    async fn doctor_without_engine_or_config() {
        let d = tempfile::tempdir().unwrap();
        let store = MemoryStore::default();
        let engine = FakeEngine {
            present: false,
            running: false,
            image: false,
            cache: true,
            rootless: Some(true),
        };
        let o = doctor(&env(
            &store,
            d.path(),
            d.path().join("nope.toml"),
            false,
            engine,
        ))
        .await;
        assert_eq!(o.exit, 1);
        let names: HashMap<&str, bool> = o.value["checks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| (c["name"].as_str().unwrap(), c["ok"].as_bool().unwrap()))
            .collect();
        assert!(!names["config"]);
        assert!(!names["engine"]);
        assert!(!names.contains_key("engine_running"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn doctor_flags_wide_key_file() {
        use std::os::unix::fs::PermissionsExt;
        let (d, p) = tmp_cfg(CFG);
        let key = d.path().join("api.key");
        std::fs::write(&key, "k").unwrap();
        std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o644)).unwrap();
        let store = MemoryStore::default();
        let o = doctor(&env(&store, d.path(), p, true, good_engine())).await;
        let perm = o.value["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "file_permissions")
            .unwrap();
        assert_eq!(perm["ok"], false);
        assert!(perm["detail"].as_str().unwrap().contains("api.key"));
    }
}
