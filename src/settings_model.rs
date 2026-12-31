//! UI-free view-model of the settings window. No GUI dependency: the window (feature `gui`)
//! only renders [`SettingsModel`] and forwards user input to it, so everything here is tested
//! with a fake [`ApiClient`].
//!
//! The row shape follows `GET /v1/repos`; the per-repo `token` and `public` fields come from
//! the token-status route and are optional, so an older daemon still parses.
#![allow(dead_code)] // only the `gui` settings window (src/gui/settings.rs) uses this, and not every item; the default build has no consumer

use serde_json::{json, Value};
use std::fmt;
use std::time::Duration;

/// Minimum / maximum automatic refresh period.
pub const REFRESH_MIN: Duration = Duration::from_secs(1);
pub const REFRESH_MAX: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
}

/// What the model asks the daemon to do; the client turns it into an authenticated HTTP call.
#[derive(Clone, PartialEq)]
pub struct Request {
    pub method: Method,
    pub path: String,
    pub body: Option<Value>,
    /// The body carries a secret: never print it.
    pub secret: bool,
}

impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut d = f.debug_struct("Request");
        d.field("method", &self.method).field("path", &self.path);
        if self.secret {
            d.field("body", &"<redacted>");
        } else {
            d.field("body", &self.body);
        }
        d.finish()
    }
}

/// The error text of a client that found no resident process (see [`SettingsModel::resident_down`]).
pub const NOT_RUNNING: &str = "the runpool resident process is not running";

/// HTTP boundary. Implementations return the parsed JSON body, or a message for the user.
pub trait ApiClient {
    fn send(&self, req: &Request) -> Result<Value, String>;
}

/// Secret text that is never rendered, formatted or kept after submit.
#[derive(Default)]
pub struct MaskedBuffer(String);

impl MaskedBuffer {
    pub fn push_str(&mut self, s: &str) {
        self.0.push_str(s);
    }
    pub fn set(&mut self, s: &str) {
        self.clear();
        self.0.push_str(s);
    }
    pub fn len(&self) -> usize {
        self.0.chars().count()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// What a password field shows: one bullet per character.
    pub fn masked(&self) -> String {
        "•".repeat(self.len())
    }
    pub fn clear(&mut self) {
        // Overwrite before dropping so the old bytes do not linger in the allocation.
        let n = self.0.len();
        self.0.clear();
        self.0.extend(std::iter::repeat_n('\0', n));
        self.0.clear();
    }
    fn take(&mut self) -> String {
        std::mem::take(&mut self.0)
    }
}

impl fmt::Debug for MaskedBuffer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MaskedBuffer(<{} chars>)", self.len())
    }
}

impl fmt::Display for MaskedBuffer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.masked())
    }
}

impl Drop for MaskedBuffer {
    fn drop(&mut self) {
        self.clear();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenStatus {
    Stored { last_check: Option<String> },
    Missing,
    Unknown,
}

impl TokenStatus {
    pub fn text(&self) -> String {
        match self {
            TokenStatus::Stored {
                last_check: Some(t),
            } => format!("stored (checked {t})"),
            TokenStatus::Stored { last_check: None } => "stored".into(),
            TokenStatus::Missing => "missing".into(),
            TokenStatus::Unknown => "unknown".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    Image(String),
    Dockerfile(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoRow {
    pub id: String,
    pub enabled: bool,
    pub state: String,
    pub source: Source,
    pub size: usize,
    pub labels: Vec<String>,
    pub token: TokenStatus,
    /// Slots that are not idle/stopped (i.e. doing something).
    pub active_slots: usize,
    pub total_slots: usize,
    pub last_error: Option<String>,
    /// The API says the repository is public: self-hosted runners there are a risk.
    pub public: bool,
    /// `isolation = "custom"`.
    pub custom: bool,
    pub nested_containers: bool,
}

impl RepoRow {
    pub fn slots_text(&self) -> String {
        format!("{}/{}", self.active_slots, self.total_slots)
    }
}

/// How a status is drawn; the window maps each to a colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Good,
    Warn,
    Idle,
    Bad,
}

/// Tone of `RepoRow::state`, as the daemon reports it: running, draining, failed, disabled,
/// stopped. Anything else reads as idle rather than as a problem.
pub fn state_tone(state: &str) -> Tone {
    match state {
        "running" => Tone::Good,
        "draining" => Tone::Warn,
        "failed" => Tone::Bad,
        _ => Tone::Idle,
    }
}

impl TokenStatus {
    /// A token that is not stored (or cannot be told) needs the user to act.
    pub fn needs_attention(&self) -> bool {
        !matches!(self, TokenStatus::Stored { .. })
    }
}

fn mentions_public(w: &str) -> bool {
    w.to_ascii_lowercase().contains("public")
}

/// Parse a `GET /v1/repos` body. Rows that lack an `id` are skipped. Returns the rows and the
/// top-level warnings.
pub fn parse_repos(v: &Value) -> (Vec<RepoRow>, Vec<String>) {
    let strs = |v: Option<&Value>| -> Vec<String> {
        v.and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|s| s.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };
    let rows = v["repos"]
        .as_array()
        .map(|a| a.iter().filter_map(parse_row).collect())
        .unwrap_or_default();
    (rows, strs(v.get("warnings")))
}

fn parse_row(r: &Value) -> Option<RepoRow> {
    let id = r["id"].as_str()?.to_string();
    let slots = r["slots"].as_array().cloned().unwrap_or_default();
    let active = slots
        .iter()
        .filter(|s| !matches!(s["phase"].as_str(), Some("idle" | "stopped") | None))
        .count();
    let last_error = r["error"].as_str().map(String::from).or_else(|| {
        slots
            .iter()
            .find_map(|s| s["last_error"].as_str().map(String::from))
    });
    let source = match r["dockerfile"].as_str() {
        Some(d) => Source::Dockerfile(d.into()),
        None => Source::Image(r["image"].as_str().unwrap_or_default().into()),
    };
    let token = match r.get("token") {
        Some(t) => match t["status"].as_str() {
            Some("stored") => TokenStatus::Stored {
                last_check: t["last_check"].as_str().map(String::from),
            },
            Some("missing") => TokenStatus::Missing,
            _ => TokenStatus::Unknown,
        },
        None => TokenStatus::Unknown,
    };
    Some(RepoRow {
        enabled: r["enabled"].as_bool().unwrap_or(false),
        state: r["state"].as_str().unwrap_or("").into(),
        source,
        size: r["size"].as_u64().unwrap_or(0) as usize,
        labels: r["labels"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|s| s.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default(),
        token,
        active_slots: active,
        total_slots: slots.len(),
        last_error,
        public: r["public"].as_bool().unwrap_or(false),
        custom: r["isolation"] == "custom",
        nested_containers: r["nested_containers"].as_bool().unwrap_or(false),
        id,
    })
}

/// Raw add-repo form input.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct AddForm {
    pub repo: String,
    pub size: String,
    /// Comma-separated.
    pub labels: String,
    pub image: String,
    pub dockerfile: String,
    /// `isolation = "custom"`.
    pub custom: bool,
    pub nested_containers: bool,
}

/// Validate the form; on success the JSON body for `POST /v1/repos`.
pub fn validate_add(f: &AddForm) -> Result<Value, String> {
    let repo = f.repo.trim();
    match repo.split_once('/') {
        Some((o, n)) if valid_part(o) && valid_part(n) && !n.contains('/') => {}
        _ => return Err("repository must be written owner/name".into()),
    }
    let size: usize = f
        .size
        .trim()
        .parse()
        .map_err(|_| "size must be a whole number".to_string())?;
    if size < 1 {
        return Err("size must be at least 1".into());
    }
    let labels: Vec<&str> = f
        .labels
        .split(',')
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let (image, dockerfile) = (f.image.trim(), f.dockerfile.trim());
    let mut body = json!({"repo": repo, "size": size});
    if !labels.is_empty() {
        body["labels"] = json!(labels);
    }
    match (image.is_empty(), dockerfile.is_empty()) {
        (false, true) => body["image"] = json!(image),
        (true, false) => body["dockerfile"] = json!(dockerfile),
        (true, true) => return Err("give either an image or a Dockerfile".into()),
        (false, false) => return Err("give an image or a Dockerfile, not both".into()),
    }
    if f.custom {
        body["isolation"] = json!("custom");
    }
    if f.nested_containers {
        body["nested_containers"] = json!(true);
    }
    Ok(body)
}

fn valid_part(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

pub fn add_request(body: Value) -> Request {
    Request {
        method: Method::Post,
        path: "/v1/repos".into(),
        body: Some(body),
        secret: false,
    }
}

pub fn remove_request(id: &str) -> Request {
    Request {
        method: Method::Delete,
        path: format!("/v1/repos/{id}"),
        body: None,
        secret: false,
    }
}

pub fn enable_request(id: &str, enabled: bool) -> Request {
    Request {
        method: Method::Post,
        path: if enabled { "/v1/enable" } else { "/v1/disable" }.into(),
        body: Some(json!({"id": id})),
        secret: false,
    }
}

pub fn config_request(id: &str) -> Request {
    Request {
        method: Method::Get,
        path: format!("/v1/repos/{id}"),
        body: None,
        secret: false,
    }
}

/// `PUT /v1/repos/<id>` replaces the whole configuration, so `config` is the one the daemon
/// returned with only the edited fields changed.
pub fn update_request(id: &str, config: Value) -> Request {
    Request {
        method: Method::Put,
        path: format!("/v1/repos/{id}"),
        body: Some(config),
        secret: false,
    }
}

/// Write the edited fields of a validated form body into the daemon's own `config`, leaving
/// every key this window does not know about as it was. Choosing an image drops the
/// Dockerfile key and the other way round; empty labels are written as an empty list because
/// `validate_add` leaves them out.
fn apply_edit(config: &mut Value, body: &Value) {
    config["size"] = body["size"].clone();
    config["labels"] = body.get("labels").cloned().unwrap_or_else(|| json!([]));
    let (set, unset) = if body.get("image").is_some() {
        ("image", "dockerfile")
    } else {
        ("dockerfile", "image")
    };
    config[set] = body[set].clone();
    if let Some(o) = config.as_object_mut() {
        o.remove(unset);
        // `validate_add` leaves defaults out, so a missing key means "back to the default".
        for key in ["isolation", "nested_containers"] {
            match body.get(key) {
                Some(v) => o.insert(key.into(), v.clone()),
                None => o.remove(key),
            };
        }
    }
}

/// Token route per sibling v0.3b-1: `PUT /v1/repos/<id>/token` with `{"token": ...}`.
fn token_request(id: &str, token: String) -> Request {
    Request {
        method: Method::Put,
        path: format!("/v1/repos/{id}/token"),
        body: Some(json!({"token": token})),
        secret: true,
    }
}

/// Whether the periodic refresh is due, given time since the last one.
pub fn refresh_due(since_last: Duration, interval: Duration) -> bool {
    since_last >= interval.clamp(REFRESH_MIN, REFRESH_MAX)
}

#[derive(Default)]
pub struct SettingsModel {
    pub rows: Vec<RepoRow>,
    pub warnings: Vec<String>,
    /// Set when the last add response indicates a public repository.
    pub public_warning: Option<String>,
    pub error: Option<String>,
    pub token_input: MaskedBuffer,
    pub add_form: AddForm,
}

impl fmt::Debug for SettingsModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SettingsModel")
            .field("rows", &self.rows)
            .field("warnings", &self.warnings)
            .field("public_warning", &self.public_warning)
            .field("error", &self.error)
            .field("token_input", &self.token_input)
            .field("add_form", &self.add_form)
            .finish()
    }
}

impl SettingsModel {
    pub fn refresh(&mut self, c: &dyn ApiClient) {
        let req = Request {
            method: Method::Get,
            path: "/v1/repos".into(),
            body: None,
            secret: false,
        };
        match c.send(&req) {
            Ok(v) => {
                let (rows, warnings) = parse_repos(&v);
                self.rows = rows;
                self.warnings = warnings;
                self.error = None;
            }
            Err(e) => self.error = Some(e),
        }
    }

    fn run(&mut self, c: &dyn ApiClient, req: Request) -> Option<Value> {
        match c.send(&req) {
            Ok(v) => {
                self.error = None;
                Some(v)
            }
            Err(e) => {
                self.error = Some(e);
                None
            }
        }
    }

    /// Submit the add form; clears it on success and refreshes the list. Returns whether the
    /// daemon accepted the add: an error from the refresh after it is not a refusal.
    pub fn add(&mut self, c: &dyn ApiClient) -> bool {
        let body = match validate_add(&self.add_form) {
            Ok(b) => b,
            Err(e) => {
                self.error = Some(e);
                return false;
            }
        };
        let Some(v) = self.run(c, add_request(body)) else {
            return false;
        };
        self.public_warning = v["warnings"]
            .as_array()
            .and_then(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .find(|w| mentions_public(w))
            })
            .map(String::from);
        self.add_form = AddForm::default();
        self.refresh(c);
        true
    }

    pub fn remove(&mut self, c: &dyn ApiClient, id: &str) {
        if self.run(c, remove_request(id)).is_some() {
            self.refresh(c);
        }
    }

    pub fn set_enabled(&mut self, c: &dyn ApiClient, id: &str, enabled: bool) {
        if self.run(c, enable_request(id, enabled)).is_some() {
            self.refresh(c);
        }
    }

    /// Send the typed token. The buffer is cleared whether or not the call succeeds, so a
    /// failed submit never leaves the secret sitting in the window.
    pub fn set_token(&mut self, c: &dyn ApiClient, id: &str) {
        if self.token_input.is_empty() {
            self.error = Some("enter a token first".into());
            return;
        }
        let req = token_request(id, self.token_input.take());
        self.token_input.clear();
        if self.run(c, req).is_some() {
            self.refresh(c);
        }
    }

    /// Edit a repository: fetch its configuration, change what the form holds, put it back.
    /// The id comes from `id`, never from the form. Returns whether the daemon accepted the
    /// edit (also when it reported `changed: false`).
    pub fn update(&mut self, c: &dyn ApiClient, id: &str, form: &AddForm) -> bool {
        let form = AddForm {
            repo: id.into(),
            ..form.clone()
        };
        let body = match validate_add(&form) {
            Ok(b) => b,
            Err(e) => {
                self.error = Some(e);
                return false;
            }
        };
        let Some(shown) = self.run(c, config_request(id)) else {
            return false;
        };
        let mut config = shown["config"].clone();
        apply_edit(&mut config, &body);
        if self.run(c, update_request(id, config)).is_none() {
            return false;
        }
        self.refresh(c);
        true
    }

    pub fn has_public_warning(&self) -> bool {
        self.public_warning.is_some() || self.rows.iter().any(|r| r.public)
    }

    /// The last call found no resident process: the window shows that instead of the list.
    pub fn resident_down(&self) -> bool {
        self.error.as_deref() == Some(NOT_RUNNING)
    }

    /// Validate the add form and hand it to the worker. The form is emptied at once and
    /// comes back in [`Snapshot::refused_add`] if the daemon refuses it.
    pub fn add_command(&mut self) -> Option<Command> {
        if let Err(e) = validate_add(&self.add_form) {
            self.error = Some(e);
            return None;
        }
        Some(Command::Add(std::mem::take(&mut self.add_form)))
    }

    /// Move the typed token into a command; the field is empty from this call on.
    pub fn token_command(&mut self, id: &str) -> Option<Command> {
        if self.token_input.is_empty() {
            self.error = Some("enter a token first".into());
            return None;
        }
        Some(Command::SetToken {
            id: id.into(),
            token: std::mem::take(&mut self.token_input),
        })
    }

    /// Take over what the worker reports after a command.
    pub fn apply(&mut self, s: Snapshot) {
        // Only into an empty form: whatever the user has typed since is not overwritten.
        if let Some(form) = s.refused_add {
            if self.add_form.repo.is_empty() {
                self.add_form = form;
            }
        }
        self.rows = s.rows;
        self.warnings = s.warnings;
        self.error = s.error;
        if s.public_warning.is_some() {
            self.public_warning = s.public_warning;
        }
    }
}

/// What the window asks the worker thread to do.
#[derive(Debug)]
pub enum Command {
    Refresh,
    Add(AddForm),
    Remove(String),
    SetEnabled(String, bool),
    SetToken {
        id: String,
        token: MaskedBuffer,
    },
    /// Replace the settings of `id` with those in the form (its `repo` is ignored).
    Update {
        id: String,
        form: AddForm,
    },
}

/// What the worker reports back after a command: everything the window renders.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Snapshot {
    pub rows: Vec<RepoRow>,
    pub warnings: Vec<String>,
    /// Set only by the reply to an add: the repository is public.
    pub public_warning: Option<String>,
    pub error: Option<String>,
    /// The form of an add the daemon refused. It travels with the reply to that add, so a
    /// refresh reply that overtakes it cannot take it.
    pub refused_add: Option<AddForm>,
    /// Set only by the reply to an edit the daemon accepted: the edit form can close.
    pub updated: Option<String>,
    /// Set only by the reply to an add the daemon accepted: the repository just added.
    pub added: Option<String>,
}

/// The worker thread's side: runs commands against the daemon with a blocking client.
#[derive(Default)]
pub struct Backend {
    model: SettingsModel,
}

impl Backend {
    pub fn run(&mut self, c: &dyn ApiClient, cmd: Command) -> Snapshot {
        let m = &mut self.model;
        m.public_warning = None;
        let mut refused_add = None;
        let mut updated = None;
        let mut added = None;
        match cmd {
            Command::Refresh => m.refresh(c),
            Command::Add(form) => {
                m.add_form = form.clone();
                if m.add(c) {
                    added = Some(form.repo.trim().to_string());
                } else {
                    refused_add = Some(form);
                }
            }
            Command::Remove(id) => m.remove(c, &id),
            Command::SetEnabled(id, on) => m.set_enabled(c, &id, on),
            Command::SetToken { id, token } => {
                m.token_input = token;
                m.set_token(c, &id);
            }
            Command::Update { id, form } => {
                if m.update(c, &id, &form) {
                    updated = Some(id);
                }
            }
        }
        Snapshot {
            rows: m.rows.clone(),
            warnings: m.warnings.clone(),
            public_warning: m.public_warning.take(),
            error: m.error.clone(),
            refused_add,
            updated,
            added,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Fake {
        calls: RefCell<Vec<Request>>,
        reply: RefCell<Result<Value, String>>,
    }
    impl Fake {
        fn new(reply: Value) -> Self {
            Fake {
                calls: RefCell::new(vec![]),
                reply: RefCell::new(Ok(reply)),
            }
        }
    }
    impl ApiClient for Fake {
        fn send(&self, req: &Request) -> Result<Value, String> {
            self.calls.borrow_mut().push(req.clone());
            self.reply.borrow().clone()
        }
    }

    #[test]
    fn state_tones_cover_daemon_states() {
        assert_eq!(state_tone("running"), Tone::Good);
        assert_eq!(state_tone("draining"), Tone::Warn);
        assert_eq!(state_tone("failed"), Tone::Bad);
        assert_eq!(state_tone("stopped"), Tone::Idle);
        assert_eq!(state_tone("disabled"), Tone::Idle);
        assert_eq!(state_tone(""), Tone::Idle);
    }

    #[test]
    fn only_unset_tokens_need_attention() {
        assert!(!TokenStatus::Stored { last_check: None }.needs_attention());
        assert!(TokenStatus::Missing.needs_attention());
        assert!(TokenStatus::Unknown.needs_attention());
    }

    fn sample() -> Value {
        json!({"repos": [
            {"id": "o/a", "enabled": true, "size": 2, "image": "img:1", "labels": ["x", "y"],
             "state": "running", "error": null,
             "token": {"status": "stored", "last_check": "2026-01-01T00:00:00Z"},
             "slots": [{"phase": "idle", "last_error": null},
                       {"phase": "running", "last_error": "boom"}]},
            {"id": "o/b", "enabled": false, "size": 1, "image": "", "dockerfile": "D",
             "labels": [], "state": "disabled", "public": true,
             "token": {"status": "missing", "last_check": null}, "slots": []},
            {"nope": 1}
        ], "warnings": ["w"]})
    }

    fn form() -> AddForm {
        AddForm {
            repo: "o/n".into(),
            size: "2".into(),
            labels: "a, b,".into(),
            image: "img".into(),
            dockerfile: String::new(),
            custom: false,
            nested_containers: false,
        }
    }

    #[test]
    fn parses_rows() {
        let (rows, w) = parse_repos(&sample());
        assert_eq!(w, ["w"]);
        assert_eq!(rows.len(), 2);
        let a = &rows[0];
        assert!(a.enabled);
        assert_eq!(a.source, Source::Image("img:1".into()));
        assert_eq!(
            (a.size, a.labels.clone()),
            (2, vec!["x".into(), "y".into()])
        );
        assert_eq!(a.slots_text(), "1/2");
        assert_eq!(a.last_error.as_deref(), Some("boom"));
        assert_eq!(a.token.text(), "stored (checked 2026-01-01T00:00:00Z)");
        let b = &rows[1];
        assert_eq!(b.source, Source::Dockerfile("D".into()));
        assert_eq!(b.token, TokenStatus::Missing);
        assert_eq!(b.token.text(), "missing");
        assert!(b.public && !a.public);
    }

    #[test]
    fn missing_token_field_is_unknown() {
        let (rows, _) = parse_repos(&json!({"repos": [{"id": "o/a"}]}));
        assert_eq!(rows[0].token, TokenStatus::Unknown);
    }

    #[test]
    fn validates_add_input() {
        let b = validate_add(&form()).unwrap();
        assert_eq!(
            b,
            json!({"repo": "o/n", "size": 2, "labels": ["a", "b"], "image": "img"})
        );
        for bad in ["n", "o/", "/n", "o/n/x", "o n/x"] {
            let f = AddForm {
                repo: bad.into(),
                ..form()
            };
            assert!(validate_add(&f).is_err(), "{bad}");
        }
        for bad in ["0", "-1", "x", ""] {
            let f = AddForm {
                size: bad.into(),
                ..form()
            };
            assert!(validate_add(&f).is_err(), "{bad}");
        }
        let both = AddForm {
            dockerfile: "D".into(),
            ..form()
        };
        assert!(validate_add(&both).is_err());
        let neither = AddForm {
            image: String::new(),
            ..form()
        };
        assert!(validate_add(&neither).is_err());
        let df = AddForm {
            image: String::new(),
            dockerfile: "D".into(),
            ..form()
        };
        assert_eq!(validate_add(&df).unwrap()["dockerfile"], "D");
    }

    #[test]
    fn requests_have_expected_shape() {
        let r = remove_request("o/a");
        assert_eq!(
            (r.method, r.path.as_str()),
            (Method::Delete, "/v1/repos/o/a")
        );
        let e = enable_request("o/a", true);
        assert_eq!(
            (e.path.as_str(), e.body),
            ("/v1/enable", Some(json!({"id": "o/a"})))
        );
        assert_eq!(enable_request("o/a", false).path, "/v1/disable");
    }

    #[test]
    fn add_sends_clears_form_and_refreshes() {
        let c = Fake::new(json!({"repos": [], "warnings": []}));
        let mut m = SettingsModel {
            add_form: form(),
            ..Default::default()
        };
        m.add(&c);
        let calls = c.calls.borrow();
        assert_eq!(calls[0].method, Method::Post);
        assert_eq!(calls[1].method, Method::Get);
        assert!(m.add_form.repo.is_empty());
        assert!(m.error.is_none());
    }

    #[test]
    fn invalid_add_sends_nothing() {
        let c = Fake::new(json!({}));
        let mut m = SettingsModel::default();
        m.add(&c);
        assert!(c.calls.borrow().is_empty());
        assert!(m.error.is_some());
    }

    #[test]
    fn public_warning_from_row_or_add_response() {
        let mut m = SettingsModel::default();
        assert!(!m.has_public_warning());
        m.refresh(&Fake::new(sample()));
        assert!(m.has_public_warning());
        let mut m = SettingsModel {
            add_form: form(),
            ..Default::default()
        };
        m.add(&Fake::new(
            json!({"warnings": ["o/n is a PUBLIC repository"]}),
        ));
        assert!(m.public_warning.is_some() && m.has_public_warning());
    }

    #[test]
    fn api_error_is_surfaced_and_keeps_rows() {
        let c = Fake::new(json!({}));
        let mut m = SettingsModel::default();
        m.refresh(&Fake::new(sample()));
        *c.reply.borrow_mut() = Err("down".into());
        m.refresh(&c);
        assert_eq!(m.error.as_deref(), Some("down"));
        assert_eq!(m.rows.len(), 2);
    }

    #[test]
    fn token_is_sent_then_cleared_and_never_printed() {
        let secret = "ghp_SUPERSECRET123";
        let c = Fake::new(json!({"repos": []}));
        let mut m = SettingsModel::default();
        m.token_input.set(secret);
        assert_eq!(m.token_input.masked().chars().count(), secret.len());
        for s in [
            format!("{:?}", m),
            format!("{:?}", m.token_input),
            format!("{}", m.token_input),
            m.token_input.masked(),
        ] {
            assert!(!s.contains("SECRET"), "{s}");
        }
        m.set_token(&c, "o/a");
        assert!(m.token_input.is_empty());
        let calls = c.calls.borrow();
        let req = &calls[0];
        assert_eq!(
            (req.method, req.path.as_str()),
            (Method::Put, "/v1/repos/o/a/token")
        );
        assert_eq!(req.body.as_ref().unwrap()["token"], secret);
        assert!(!format!("{req:?}").contains("SECRET"));
    }

    #[test]
    fn token_cleared_even_when_submit_fails() {
        let c = Fake::new(json!({}));
        *c.reply.borrow_mut() = Err("nope".into());
        let mut m = SettingsModel::default();
        m.token_input.set("secret");
        m.set_token(&c, "o/a");
        assert!(m.token_input.is_empty());
        assert_eq!(m.error.as_deref(), Some("nope"));
    }

    #[test]
    fn empty_token_sends_nothing() {
        let c = Fake::new(json!({}));
        let mut m = SettingsModel::default();
        m.set_token(&c, "o/a");
        assert!(c.calls.borrow().is_empty());
    }

    #[test]
    fn worker_runs_commands_and_reports_a_snapshot() {
        let c = Fake::new(sample());
        let mut b = Backend::default();
        let s = b.run(&c, Command::Refresh);
        assert_eq!((s.rows.len(), s.error), (2, None));
        let s = b.run(&c, Command::SetEnabled("o/a".into(), false));
        let paths: Vec<_> = c.calls.borrow().iter().map(|r| r.path.clone()).collect();
        assert_eq!(paths, ["/v1/repos", "/v1/disable", "/v1/repos"]);
        assert_eq!(s.rows.len(), 2);
    }

    #[test]
    fn public_warning_is_reported_once() {
        let c = Fake::new(json!({"warnings": ["o/n is a PUBLIC repository"]}));
        let mut b = Backend::default();
        let first = b.run(&c, Command::Add(form()));
        assert!(first.public_warning.is_some());
        assert!(b.run(&c, Command::Refresh).public_warning.is_none());
    }

    #[test]
    fn token_command_moves_the_secret_out_of_the_model() {
        let c = Fake::new(json!({"repos": []}));
        let mut m = SettingsModel::default();
        m.token_input.set("ghp_SUPERSECRET123");
        let cmd = m.token_command("o/a").unwrap();
        assert!(m.token_input.is_empty());
        assert!(!format!("{cmd:?}").contains("SECRET"));
        Backend::default().run(&c, cmd);
        let calls = c.calls.borrow();
        assert_eq!(
            calls[0].body.as_ref().unwrap()["token"],
            "ghp_SUPERSECRET123"
        );
        assert!(m.token_command("o/a").is_none());
        assert!(m.error.is_some());
    }

    #[test]
    fn refused_add_gives_the_form_back_even_after_a_refresh_reply() {
        let mut m = SettingsModel {
            add_form: form(),
            ..Default::default()
        };
        assert!(matches!(m.add_command(), Some(Command::Add(_))));
        assert!(m.add_form.repo.is_empty());
        // A refresh that was already in flight answers first.
        m.apply(Snapshot::default());
        assert!(m.add_form.repo.is_empty());
        // The daemon refuses the add: the form comes back with that reply.
        let c = Fake::new(json!({}));
        *c.reply.borrow_mut() = Err("conflict".into());
        let s = Backend::default().run(&c, Command::Add(form()));
        assert!(s.refused_add.is_some());
        m.apply(s);
        assert_eq!(
            (m.add_form.repo.as_str(), m.error.as_deref()),
            ("o/n", Some("conflict"))
        );
    }

    #[test]
    fn accepted_add_names_the_repo_whose_token_input_opens() {
        let c = Fake::new(json!({}));
        let s = Backend::default().run(&c, Command::Add(form()));
        assert_eq!(s.added.as_deref(), Some("o/n"));
    }

    #[test]
    fn refused_add_does_not_open_a_token_input() {
        let c = Fake::new(json!({}));
        *c.reply.borrow_mut() = Err("conflict".into());
        let s = Backend::default().run(&c, Command::Add(form()));
        assert_eq!(s.added, None);
    }

    #[test]
    fn failed_refresh_after_an_accepted_add_does_not_give_the_form_back() {
        /// Accepts the add, then fails every later call.
        struct AcceptThenFail(RefCell<usize>);
        impl ApiClient for AcceptThenFail {
            fn send(&self, _: &Request) -> Result<Value, String> {
                let mut n = self.0.borrow_mut();
                *n += 1;
                if *n == 1 {
                    Ok(json!({}))
                } else {
                    Err("down".into())
                }
            }
        }
        let s = Backend::default().run(&AcceptThenFail(RefCell::new(0)), Command::Add(form()));
        assert_eq!(s.error.as_deref(), Some("down"));
        assert!(s.refused_add.is_none());
    }

    #[test]
    fn accepted_add_leaves_the_form_empty_and_a_refused_one_keeps_typing() {
        let c = Fake::new(json!({"repos": []}));
        let s = Backend::default().run(&c, Command::Add(form()));
        assert!(s.refused_add.is_none());
        let mut m = SettingsModel::default();
        m.apply(s);
        assert!(m.add_form.repo.is_empty());
        // Text typed while a refused add was in flight is not overwritten.
        m.add_form.repo = "x/y".into();
        m.apply(Snapshot {
            refused_add: Some(form()),
            error: Some("no".into()),
            ..Default::default()
        });
        assert_eq!(m.add_form.repo, "x/y");
    }

    #[test]
    fn add_sends_isolation_only_when_it_differs_from_the_default() {
        let mut f = AddForm {
            repo: "o/n".into(),
            size: "1".into(),
            image: "i".into(),
            ..Default::default()
        };
        let plain = validate_add(&f).unwrap();
        assert!(plain.get("isolation").is_none() && plain.get("nested_containers").is_none());
        f.custom = true;
        f.nested_containers = true;
        let body = validate_add(&f).unwrap();
        assert_eq!(body["isolation"], "custom");
        assert_eq!(body["nested_containers"], true);
    }

    #[test]
    fn rows_carry_isolation() {
        let (rows, _) = parse_repos(&json!({"repos": [
            {"id": "o/a", "isolation": "custom", "nested_containers": true},
            {"id": "o/b", "isolation": "strict", "nested_containers": false}]}));
        assert!(rows[0].custom && rows[0].nested_containers);
        assert!(!rows[1].custom && !rows[1].nested_containers);
    }

    fn edit_form() -> AddForm {
        AddForm {
            repo: "ignored/x".into(),
            size: "4".into(),
            labels: "p, q".into(),
            image: String::new(),
            dockerfile: "Dockerfile.ci".into(),
            custom: true,
            nested_containers: true,
        }
    }

    fn shown() -> Value {
        json!({"repo": {}, "config": {"repo": "o/a", "size": 2, "image": "img:1",
            "labels": ["x"], "future_key": {"k": 1}}})
    }

    #[test]
    fn edit_reads_then_puts_the_config_with_only_edited_fields_changed() {
        let c = Fake::new(shown());
        let mut m = SettingsModel::default();
        assert!(m.update(&c, "o/a", &edit_form()));
        let calls = c.calls.borrow();
        let seq: Vec<_> = calls.iter().map(|r| (r.method, r.path.as_str())).collect();
        assert_eq!(
            seq,
            [
                (Method::Get, "/v1/repos/o/a"),
                (Method::Put, "/v1/repos/o/a"),
                (Method::Get, "/v1/repos")
            ]
        );
        assert_eq!(
            calls[1].body,
            Some(json!({"repo": "o/a", "size": 4, "labels": ["p", "q"],
                "dockerfile": "Dockerfile.ci", "isolation": "custom", "nested_containers": true,
                "future_key": {"k": 1}}))
        );
    }

    #[test]
    fn edit_can_go_back_to_strict_without_nested_containers() {
        let c = Fake::new(json!({"config": {"repo": "o/a", "size": 1, "image": "i",
            "isolation": "custom", "nested_containers": true}}));
        let form = AddForm {
            custom: false,
            nested_containers: false,
            ..edit_form()
        };
        assert!(SettingsModel::default().update(&c, "o/a", &form));
        let sent = c.calls.borrow()[1].body.clone().unwrap();
        let repo: crate::config::RepoConfig = serde_json::from_value(sent).unwrap();
        assert!(repo.is_strict() && !repo.nested_containers);
    }

    #[test]
    fn edit_can_empty_labels_and_switch_to_an_image() {
        let c = Fake::new(json!({"config": {"repo": "o/a", "size": 1, "dockerfile": "D"}}));
        let f = AddForm {
            labels: String::new(),
            image: "i:2".into(),
            dockerfile: String::new(),
            custom: false,
            nested_containers: false,
            ..edit_form()
        };
        assert!(SettingsModel::default().update(&c, "o/a", &f));
        assert_eq!(
            c.calls.borrow()[1].body,
            Some(json!({"repo": "o/a", "size": 4, "labels": [], "image": "i:2"}))
        );
    }

    #[test]
    fn invalid_edit_sends_nothing() {
        let bad = [
            AddForm {
                size: "0".into(),
                ..edit_form()
            },
            AddForm {
                size: "x".into(),
                ..edit_form()
            },
            AddForm {
                image: "i".into(),
                ..edit_form()
            },
            AddForm {
                dockerfile: String::new(),
                ..edit_form()
            },
        ];
        for f in bad {
            let c = Fake::new(shown());
            let mut m = SettingsModel::default();
            assert!(!m.update(&c, "o/a", &f));
            assert!(c.calls.borrow().is_empty());
            assert!(m.error.is_some());
        }
    }

    #[test]
    fn unchanged_edit_is_accepted_and_a_refused_one_is_not() {
        let c = Fake::new(json!({"changed": false, "config": {"repo": "o/a"}}));
        let s = Backend::default().run(
            &c,
            Command::Update {
                id: "o/a".into(),
                form: edit_form(),
            },
        );
        assert_eq!((s.updated.as_deref(), s.error), (Some("o/a"), None));
        *c.reply.borrow_mut() = Err("422".into());
        let s = Backend::default().run(
            &c,
            Command::Update {
                id: "o/a".into(),
                form: edit_form(),
            },
        );
        assert_eq!((s.updated, s.error.as_deref()), (None, Some("422")));
    }

    #[test]
    fn invalid_form_makes_no_command() {
        let mut m = SettingsModel::default();
        assert!(m.add_command().is_none());
        assert!(m.error.is_some());
    }

    #[test]
    fn down_resident_is_told_apart_from_other_errors() {
        let mut m = SettingsModel::default();
        m.refresh(&Fake::new(json!({})));
        assert!(!m.resident_down());
        let c = Fake::new(json!({}));
        *c.reply.borrow_mut() = Err(NOT_RUNNING.into());
        m.refresh(&c);
        assert!(m.resident_down());
    }

    #[test]
    fn refresh_interval_is_clamped_to_one_to_two_seconds() {
        let s = Duration::from_secs;
        assert!(!refresh_due(Duration::from_millis(900), s(1)));
        assert!(refresh_due(s(1), s(1)));
        // A too-long interval is capped at 2 s, a too-short one raised to 1 s.
        assert!(refresh_due(s(2), s(10)));
        assert!(!refresh_due(Duration::from_millis(500), Duration::ZERO));
    }
}
