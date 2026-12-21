//! The localhost HTTP API (JSON). Every route requires the local key; responses never carry
//! token values: the token route only writes, and status reports presence.

use crate::config::RepoConfig;
use crate::daemon::{Daemon, DaemonError, PoolFactory};
use crate::token::{self, Ctx as TokenCtx};
use anyhow::{bail, Result};
use axum::body::Body;
use axum::extract::{Path, Query, Request, State};
use axum::http::{header, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

struct Api<F: PoolFactory> {
    daemon: Arc<Daemon<F>>,
    key: String,
    tokens: Arc<TokenCtx>,
}

type Shared<F> = State<Arc<Api<F>>>;

/// Bind a listener, refusing anything but a loopback address.
pub async fn bind(addr: SocketAddr) -> Result<tokio::net::TcpListener> {
    if !addr.ip().is_loopback() {
        bail!("refusing to listen on {addr}: the API is for this machine only (127.0.0.1)");
    }
    Ok(tokio::net::TcpListener::bind(addr).await?)
}

pub fn router<F: PoolFactory>(
    daemon: Arc<Daemon<F>>,
    key: String,
    tokens: Arc<TokenCtx>,
) -> Router {
    let api = Arc::new(Api {
        daemon,
        key,
        tokens,
    });
    Router::new()
        .route("/v1/health", get(health::<F>))
        .route("/v1/activate", post(activate::<F>))
        .route("/v1/repos", get(list::<F>).post(add::<F>))
        .route(
            "/v1/repos/*id",
            get(show::<F>).put(put_repo::<F>).delete(remove::<F>),
        )
        .route("/v1/enable", post(enable::<F>))
        .route("/v1/disable", post(disable::<F>))
        .route("/v1/reload", post(reload::<F>))
        .route("/v1/shutdown", post(shutdown::<F>))
        .route("/v1/logs", get(logs::<F>))
        .layer(middleware::from_fn_with_state(api.clone(), auth::<F>))
        .with_state(api)
}

fn err(status: StatusCode, code: &str, message: String, hint: &str) -> Response {
    (
        status,
        Json(json!({"error": {"code": code, "message": message, "hint": hint}})),
    )
        .into_response()
}

impl IntoResponse for DaemonError {
    fn into_response(self) -> Response {
        match self {
            DaemonError::NotFound(id) => err(
                StatusCode::NOT_FOUND,
                "not_found",
                format!("no repo {id:?} in the configuration"),
                "list configured repos with GET /v1/repos",
            ),
            DaemonError::Conflict(m) => err(StatusCode::CONFLICT, "conflict", m, ""),
            DaemonError::Invalid(m) => err(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_config",
                m,
                "fix the values and retry",
            ),
            DaemonError::Internal(m) => err(StatusCode::INTERNAL_SERVER_ERROR, "internal", m, ""),
        }
    }
}

/// Compare without stopping at the first differing byte.
fn same_key(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut diff = a.len() ^ b.len();
    for (i, x) in a.iter().enumerate() {
        diff |= (*x ^ b.get(i).copied().unwrap_or(0)) as usize;
    }
    diff == 0
}

async fn auth<F: PoolFactory>(State(api): Shared<F>, req: Request, next: Next) -> Response {
    let given = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    match given {
        Some(k) if same_key(k, &api.key) => next.run(req).await,
        _ => err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "missing or wrong API key".into(),
            "send `Authorization: Bearer <contents of the api.key file>`",
        ),
    }
}

/// Extra warnings added by later work (e.g. public-repo warning); empty for now.
fn warnings() -> Vec<String> {
    vec![]
}

async fn health<F: PoolFactory>(State(api): Shared<F>) -> Json<Value> {
    Json(json!({
        "ok": true,
        "version": env!("CARGO_PKG_VERSION"),
        "pid": std::process::id(),
        "uptime_secs": api.daemon.uptime_secs(),
        "warnings": warnings(),
    }))
}

/// A second `runpool` start tells the first one; a GUI build will use this to focus its window.
async fn activate<F: PoolFactory>() -> Json<Value> {
    tracing::info!("another runpool start was redirected to this process");
    Json(json!({"ok": true}))
}

fn token_status<F: PoolFactory>(api: &Api<F>, id: &str) -> Result<Value, DaemonError> {
    token::repo_token_status(&api.tokens, id).map_err(|e| DaemonError::Internal(e.to_string()))
}

async fn list<F: PoolFactory>(State(api): Shared<F>) -> Result<Json<Value>, DaemonError> {
    let mut repos = Vec::new();
    for r in api.daemon.repos().await {
        let mut v = serde_json::to_value(&r).unwrap_or(Value::Null);
        // Repos that were removed but are still draining have no configuration to hold a token.
        if r.state != "draining" {
            v["token"] = token_status(&api, &r.id)?;
            v["cache"] = match api.daemon.cache_up(&r.id).await {
                Some(up) => json!(if up { "up" } else { "down" }),
                None => Value::Null,
            };
        }
        repos.push(v);
    }
    Ok(Json(json!({"repos": repos, "warnings": warnings()})))
}

async fn show<F: PoolFactory>(
    State(api): Shared<F>,
    Path(id): Path<String>,
) -> Result<Json<Value>, DaemonError> {
    let (status, config) = api.daemon.repo(&id).await?;
    let mut repo = serde_json::to_value(&status).unwrap_or(Value::Null);
    repo["token"] = token_status(&api, &id)?;
    Ok(Json(
        json!({"repo": repo, "config": config, "warnings": warnings()}),
    ))
}

fn changed(mut r: crate::daemon::ChangeResult) -> Json<Value> {
    r.warnings.extend(warnings());
    Json(serde_json::to_value(r).unwrap_or(Value::Null))
}

async fn add<F: PoolFactory>(
    State(api): Shared<F>,
    Json(repo): Json<RepoConfig>,
) -> Result<Json<Value>, DaemonError> {
    Ok(changed(api.daemon.add(repo).await?))
}

/// `PUT /v1/repos/<id>` replaces the repo's configuration; `PUT /v1/repos/<id>/token` stores its
/// token. The wildcard route cannot tell them apart, so a trailing `/token` counts only when the
/// whole path is not itself a configured repo (a repo literally named `token`).
async fn put_repo<F: PoolFactory>(
    State(api): Shared<F>,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, DaemonError> {
    if let Some(repo) = id.strip_suffix("/token") {
        if api.daemon.repo(&id).await.is_err() {
            return set_token(&api, repo, body).await;
        }
    }
    let repo: RepoConfig =
        serde_json::from_value(body).map_err(|e| DaemonError::Invalid(e.to_string()))?;
    Ok(changed(api.daemon.update(&id, repo).await?))
}

#[derive(Deserialize)]
struct TokenBody {
    token: String,
}

/// Never echoes or logs the value; the error text comes from the store, which does not carry it.
async fn set_token<F: PoolFactory>(
    api: &Api<F>,
    repo: &str,
    body: Value,
) -> Result<Json<Value>, DaemonError> {
    api.daemon.repo(repo).await?;
    let TokenBody { token } = serde_json::from_value(body)
        .map_err(|_| DaemonError::Invalid("expected {\"token\": \"<value>\"}".into()))?;
    let changed = token::set_repo_token(&api.tokens, repo, &token).map_err(|e| match e.code {
        "bad_args" => DaemonError::Invalid(e.to_string()),
        _ => DaemonError::Internal(e.to_string()),
    })?;
    tracing::info!(repo, changed, "token stored");
    Ok(Json(
        json!({"id": repo, "changed": changed, "token": token_status(api, repo)?}),
    ))
}

async fn remove<F: PoolFactory>(
    State(api): Shared<F>,
    Path(id): Path<String>,
) -> Result<Json<Value>, DaemonError> {
    Ok(changed(api.daemon.remove(&id).await?))
}

fn yes() -> bool {
    true
}

#[derive(Deserialize)]
struct Toggle {
    id: String,
    /// Apply at once; false only saves the change.
    #[serde(default = "yes")]
    now: bool,
}

async fn enable<F: PoolFactory>(
    State(api): Shared<F>,
    Json(t): Json<Toggle>,
) -> Result<Json<Value>, DaemonError> {
    Ok(changed(api.daemon.set_enabled(&t.id, true, t.now).await?))
}

async fn disable<F: PoolFactory>(
    State(api): Shared<F>,
    Json(t): Json<Toggle>,
) -> Result<Json<Value>, DaemonError> {
    Ok(changed(api.daemon.set_enabled(&t.id, false, t.now).await?))
}

async fn reload<F: PoolFactory>(State(api): Shared<F>) -> Result<Json<Value>, DaemonError> {
    let mut w = api.daemon.reload().await?;
    w.extend(warnings());
    Ok(Json(json!({"ok": true, "warnings": w})))
}

#[derive(Deserialize, Default)]
struct ShutdownBody {
    /// Like the second Ctrl+C: stop busy runners instead of waiting for their jobs.
    #[serde(default)]
    force: bool,
}

/// Same drain as the first Ctrl+C (`{"force": true}`: the second). Returns at once; the process
/// ends when the drain is done, so callers poll `/v1/health` to see it go.
async fn shutdown<F: PoolFactory>(
    State(api): Shared<F>,
    body: Option<Json<ShutdownBody>>,
) -> Json<Value> {
    let force = body.is_some_and(|b| b.force);
    tracing::info!(force, "shutdown requested through the API");
    api.daemon.request_shutdown(force);
    Json(json!({"ok": true, "state": if force { "forcing" } else { "draining" }}))
}

#[derive(Deserialize)]
struct LogQuery {
    tail: Option<usize>,
    #[serde(default)]
    follow: bool,
}

/// `?tail=N` returns `{"lines": [...]}`; adding `follow=true` streams the tail and then each
/// new line as plain text until the client disconnects.
async fn logs<F: PoolFactory>(State(api): Shared<F>, Query(q): Query<LogQuery>) -> Response {
    let n = q.tail.unwrap_or(100);
    if !q.follow {
        return Json(json!({"lines": api.daemon.logs.tail(n)})).into_response();
    }
    let (tail, rx) = api.daemon.logs.tail_and_subscribe(n);
    let head = tokio_stream::iter(tail);
    let live = BroadcastStream::new(rx).filter_map(|l| l.ok());
    let body = Body::from_stream(
        head.chain(live)
            .map(|l| Ok::<_, std::convert::Infallible>(format!("{l}\n"))),
    );
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], body).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::testing::MemoryStore;
    use crate::config::Config;
    use crate::daemon::testing::FakeFactory;
    use crate::daemon_client::{ClientError, DaemonClient};
    use crate::logbuf::LogBuffer;
    use crate::runtime::scratch_dir;
    use std::path::PathBuf;
    use std::time::Duration;

    const KEY: &str = "test-key";

    struct Fixture {
        fake: Arc<FakeFactory>,
        daemon: Arc<Daemon<Arc<FakeFactory>>>,
        client: DaemonClient,
        config_path: PathBuf,
        port: u16,
    }

    async fn fixture(name: &str) -> Fixture {
        let dir = scratch_dir(name);
        std::fs::create_dir_all(&dir).unwrap();
        let config_path = dir.join("config.toml");
        let config = Config::parse("[[repo]]\nrepo = \"a/b\"\nsize = 2\n").unwrap();
        let fake = Arc::new(FakeFactory::default());
        let daemon = Daemon::new(fake.clone(), config_path.clone(), config, LogBuffer::new());
        daemon.start_enabled().await;
        let listener = bind("127.0.0.1:0".parse().unwrap()).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let tokens = Arc::new(TokenCtx {
            store: Box::new(MemoryStore::default()),
            dir: dir.clone(),
            env_token: None,
        });
        let app = router(daemon.clone(), KEY.into(), tokens);
        tokio::spawn(async move { axum::serve(listener, app).await });
        Fixture {
            fake,
            daemon,
            client: DaemonClient::new(port, KEY.into()).unwrap(),
            config_path,
            port,
        }
    }

    async fn eventually(what: &str, mut ok: impl FnMut() -> bool) {
        for _ in 0..200 {
            if ok() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("timed out waiting for: {what}");
    }

    fn started(f: &Fixture) -> Vec<String> {
        let mut v: Vec<String> = f
            .fake
            .started
            .lock()
            .unwrap()
            .iter()
            .map(|r| format!("{}:{}", r.display_name(), r.size))
            .collect();
        v.sort();
        v
    }

    #[tokio::test]
    async fn missing_or_wrong_key_is_401() {
        let f = fixture("api-401").await;
        let url = format!("http://127.0.0.1:{}/v1/health", f.port);
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        assert_eq!(http.get(&url).send().await.unwrap().status(), 401);
        let wrong = http.get(&url).bearer_auth("nope").send().await.unwrap();
        assert_eq!(wrong.status(), 401);
        let body: Value = wrong.json().await.unwrap();
        assert_eq!(body["error"]["code"], "unauthorized");
        let ok = http.get(&url).bearer_auth(KEY).send().await.unwrap();
        assert_eq!(ok.status(), 200);
        let bad = DaemonClient::new(f.port, "nope".into()).unwrap();
        assert!(matches!(bad.health().await, Err(ClientError::Unauthorized)));
    }

    #[tokio::test]
    async fn refuses_non_loopback_bind() {
        for a in ["0.0.0.0:0", "[::]:0", "192.168.1.5:0"] {
            assert!(bind(a.parse().unwrap()).await.is_err(), "{a}");
        }
        assert!(bind("[::1]:0".parse().unwrap()).await.is_ok() || cfg!(not(unix)));
    }

    #[tokio::test]
    async fn adding_and_removing_a_repo_changes_the_running_pools() {
        let f = fixture("api-add-rm").await;
        assert_eq!(started(&f), ["a/b:2"]);

        let r = f
            .client
            .post("/v1/repos", &json!({"repo": "c/d", "size": 3}))
            .await
            .unwrap();
        assert_eq!(r["changed"], true);
        assert!(r["warnings"].is_array());
        assert_eq!(started(&f), ["a/b:2", "c/d:3"]);
        let saved = Config::load(&f.config_path).unwrap();
        assert_eq!(saved.repos.len(), 2);

        let list = f.client.get("/v1/repos").await.unwrap();
        let states: Vec<_> = list["repos"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| (r["id"].as_str().unwrap(), r["state"].as_str().unwrap()))
            .collect();
        assert_eq!(states, [("a/b", "running"), ("c/d", "running")]);
        assert_eq!(list["repos"][1]["slots"].as_array().unwrap().len(), 3);

        let dup = f.client.post("/v1/repos", &json!({"repo": "c/d"})).await;
        assert!(matches!(dup, Err(ClientError::Api { status: 409, .. })));
        let bad = f
            .client
            .post("/v1/repos", &json!({"repo": "nonsense"}))
            .await;
        assert!(matches!(bad, Err(ClientError::Api { status: 422, .. })));

        let r = f
            .client
            .request(reqwest::Method::DELETE, "/v1/repos/a/b", None)
            .await
            .unwrap();
        assert_eq!(r["changed"], true);
        eventually("a/b drained", || {
            f.fake.stopped.lock().unwrap().contains(&"a/b".to_string())
        })
        .await;
        assert_eq!(Config::load(&f.config_path).unwrap().repos.len(), 1);
        let missing = f
            .client
            .request(reqwest::Method::DELETE, "/v1/repos/a/b", None)
            .await;
        assert!(matches!(missing, Err(ClientError::Api { status: 404, .. })));
    }

    #[tokio::test]
    async fn updating_a_repo_restarts_its_pool_with_the_new_settings() {
        let f = fixture("api-update").await;
        let show = f.client.get("/v1/repos/a/b").await.unwrap();
        let mut cfg = show["config"].clone();
        cfg["size"] = json!(5);
        let r = f
            .client
            .request(reqwest::Method::PUT, "/v1/repos/a/b", Some(&cfg))
            .await
            .unwrap();
        assert_eq!(r["changed"], true);
        eventually("restarted with size 5", || {
            started(&f) == ["a/b:2", "a/b:5"]
        })
        .await;
        assert_eq!(f.fake.stopped.lock().unwrap().as_slice(), ["a/b"]);

        let same = f
            .client
            .request(reqwest::Method::PUT, "/v1/repos/a/b", Some(&cfg))
            .await
            .unwrap();
        assert_eq!(same["changed"], false);
        cfg["repo"] = json!("x/y");
        let rename = f
            .client
            .request(reqwest::Method::PUT, "/v1/repos/a/b", Some(&cfg))
            .await;
        assert!(matches!(rename, Err(ClientError::Api { status: 422, .. })));
    }

    #[tokio::test]
    async fn disable_and_enable_apply_unless_now_is_false() {
        let f = fixture("api-toggle").await;
        // With `now: false` the change is saved but the pool keeps running.
        let r = f
            .client
            .post("/v1/disable", &json!({"id": "a/b", "now": false}))
            .await
            .unwrap();
        assert_eq!(
            (r["changed"].as_bool(), r["applied"].as_bool()),
            (Some(true), Some(false))
        );
        assert!(f.fake.stopped.lock().unwrap().is_empty());
        assert!(!Config::load(&f.config_path).unwrap().repos[0].enabled);

        let r = f
            .client
            .post("/v1/disable", &json!({"id": "a/b"}))
            .await
            .unwrap();
        assert_eq!(r["applied"], true);
        eventually("drained", || !f.fake.stopped.lock().unwrap().is_empty()).await;
        let list = f.client.get("/v1/repos").await.unwrap();
        assert!(["draining", "disabled"].contains(&list["repos"][0]["state"].as_str().unwrap()));

        f.client
            .post("/v1/enable", &json!({"id": "a/b"}))
            .await
            .unwrap();
        eventually("started again", || started(&f).len() == 2).await;
    }

    #[tokio::test]
    async fn other_requests_are_answered_while_a_pool_is_starting() {
        let f = fixture("api-slow-start").await;
        *f.fake.start_delay.lock().unwrap() = Duration::from_millis(600);
        let daemon = f.daemon.clone();
        let add = tokio::spawn(async move {
            let repo: crate::config::RepoConfig =
                serde_json::from_value(json!({"repo": "c/d"})).unwrap();
            daemon.add(repo).await
        });
        tokio::time::sleep(Duration::from_millis(100)).await;
        tokio::time::timeout(Duration::from_millis(300), f.daemon.repos())
            .await
            .expect("listing waited for the pool to start");
        add.await.unwrap().unwrap();
        eventually("started", || started(&f).len() == 2).await;
    }

    #[tokio::test]
    async fn a_pool_that_fails_to_start_is_reported_not_fatal() {
        let f = fixture("api-fail").await;
        *f.fake.fail_for.lock().unwrap() = Some("c/d".into());
        let r = f
            .client
            .post("/v1/repos", &json!({"repo": "c/d"}))
            .await
            .unwrap();
        assert!(r["warnings"][0].as_str().unwrap().contains("no token"));
        let list = f.client.get("/v1/repos").await.unwrap();
        assert_eq!(list["repos"][1]["state"], "failed");
        assert_eq!(list["repos"][1]["error"], "no token");
    }

    #[tokio::test]
    async fn reload_applies_the_file_and_shutdown_drains_everything() {
        let f = fixture("api-reload").await;
        std::fs::write(
            &f.config_path,
            "[[repo]]\nrepo = \"a/b\"\nsize = 2\n[[repo]]\norg = \"acme\"\n",
        )
        .unwrap();
        f.client.post("/v1/reload", &Value::Null).await.unwrap();
        assert_eq!(started(&f), ["a/b:2", "acme:4"]);

        std::fs::write(&f.config_path, "nonsense = 1").unwrap();
        let bad = f.client.post("/v1/reload", &Value::Null).await;
        assert!(matches!(bad, Err(ClientError::Api { status: 422, .. })));

        f.daemon.shutdown().await;
        assert_eq!(f.fake.stopped.lock().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn health_and_logs_never_contain_the_key() {
        let f = fixture("api-logs").await;
        f.daemon.logs.push("hello from the pool".into());
        let h = f.client.health().await.unwrap();
        assert_eq!(h["ok"], true);
        assert!(h["warnings"].is_array());
        let l = f.client.get("/v1/logs?tail=5").await.unwrap();
        assert_eq!(l["lines"][0], "hello from the pool");
        let all = format!("{h}{l}{}", f.client.get("/v1/repos").await.unwrap());
        assert!(!all.contains(KEY));
    }

    #[tokio::test]
    async fn follow_streams_new_lines() {
        let f = fixture("api-follow").await;
        f.daemon.logs.push("old".into());
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        let mut resp = http
            .get(format!(
                "http://127.0.0.1:{}/v1/logs?tail=1&follow=true",
                f.port
            ))
            .bearer_auth(KEY)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.chunk().await.unwrap().unwrap(), "old\n");
        f.daemon.logs.push("new".into());
        assert_eq!(resp.chunk().await.unwrap().unwrap(), "new\n");
    }

    #[tokio::test]
    async fn shutdown_requests_a_drain_and_a_force_without_ending_the_server() {
        let f = fixture("api-shutdown").await;
        let wait = Duration::from_millis(150);
        // The fixture has no resident loop to act on the request, so the server stays up.
        assert_eq!(
            f.client.stop(wait, false).await,
            crate::daemon_client::Stopped::Alive
        );
        tokio::time::timeout(wait, f.daemon.drain_requested())
            .await
            .expect("drain requested");
        assert!(
            tokio::time::timeout(Duration::from_millis(50), f.daemon.force_requested())
                .await
                .is_err()
        );
        f.client.stop(wait, true).await;
        tokio::time::timeout(wait, f.daemon.force_requested())
            .await
            .expect("force requested");
    }

    const SECRET: &str = "ghp_SECRETVALUE123";

    async fn put_token(f: &Fixture, path: &str, key: &str, body: &str) -> (u16, String) {
        let raw = format!(
            "PUT /v1/repos/{path} HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {key}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        raw_http(f.port, &raw).await
    }

    /// Async on purpose: the tests run on a single-threaded runtime, so a blocking socket read
    /// would stop the server task that has to answer it. The timeout turns any stall into a failure.
    async fn raw_http(port: u16, req: &str) -> (u16, String) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let mut s = tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .unwrap();
        s.write_all(req.as_bytes()).await.unwrap();
        let mut out = String::new();
        tokio::time::timeout(Duration::from_secs(10), s.read_to_string(&mut out))
            .await
            .expect("response timed out")
            .unwrap();
        let status = out.split_whitespace().nth(1).unwrap().parse().unwrap();
        (status, out)
    }

    #[tokio::test]
    async fn token_status_goes_from_missing_to_stored_and_never_shows_the_value() {
        let f = fixture("api-token").await;
        let v = f.client.get("/v1/repos/a/b").await.unwrap();
        assert_eq!(v["repo"]["token"]["status"], "missing");
        assert!(v["repo"]["token"]["last_check"].is_null());
        assert_eq!(v["repo"]["slots"].as_array().unwrap().len(), 2);
        let l = f.client.get("/v1/repos").await.unwrap();
        assert_eq!(l["repos"][0]["token"]["status"], "missing");

        let body = format!("{{\"token\":\"{SECRET}\"}}");
        let (code, resp) = put_token(&f, "a/b/token", KEY, &body).await;
        assert_eq!(code, 200, "{resp}");
        assert!(resp.contains("\"stored\""), "{resp}");

        let v = f.client.get("/v1/repos/a/b").await.unwrap();
        assert_eq!(v["repo"]["token"]["status"], "stored");
        let l = f.client.get("/v1/repos").await.unwrap();
        assert_eq!(l["repos"][0]["token"]["status"], "stored");
        for text in [
            resp,
            v.to_string(),
            l.to_string(),
            f.client.get("/v1/health").await.unwrap().to_string(),
            f.client.get("/v1/logs").await.unwrap().to_string(),
            f.daemon.logs.tail(1000).join("\n"),
        ] {
            assert!(!text.contains(SECRET), "token leaked: {text}");
        }
    }

    #[tokio::test]
    async fn token_route_needs_the_key_a_known_repo_and_a_token() {
        let f = fixture("api-token-errors").await;
        let body = format!("{{\"token\":\"{SECRET}\"}}");
        assert_eq!(put_token(&f, "a/b/token", "wrong", &body).await.0, 401);
        assert_eq!(put_token(&f, "no/such/token", KEY, &body).await.0, 404);
        assert_eq!(
            put_token(&f, "a/b/token", KEY, "{\"token\":\"  \"}")
                .await
                .0,
            422
        );
        let v = f.client.get("/v1/repos/a/b").await.unwrap();
        assert_eq!(v["repo"]["token"]["status"], "missing");
    }
}
