//! UI-free view-model of the settings window. No GUI dependency: the window (feature `gui`)
//! only renders [`SettingsModel`] and forwards user input to it, so everything here is tested
//! with a fake [`ApiClient`].
//!
//! The row shape follows `GET /v1/repos`; the per-repo `token` and `public` fields come from
//! the token-status route and are optional, so an older daemon still parses.
#![allow(dead_code)] // consumed by the GUI window, which lands separately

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
}

impl RepoRow {
    pub fn slots_text(&self) -> String {
        format!("{}/{}", self.active_slots, self.total_slots)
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
        id,
    })
}

/// Raw add-repo form input.
#[derive(Debug, Default, Clone)]
pub struct AddForm {
    pub repo: String,
    pub size: String,
    /// Comma-separated.
    pub labels: String,
    pub image: String,
    pub dockerfile: String,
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

    /// Submit the add form; clears it on success and refreshes the list.
    pub fn add(&mut self, c: &dyn ApiClient) {
        let body = match validate_add(&self.add_form) {
            Ok(b) => b,
            Err(e) => {
                self.error = Some(e);
                return;
            }
        };
        if let Some(v) = self.run(c, add_request(body)) {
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
        }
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

    pub fn has_public_warning(&self) -> bool {
        self.public_warning.is_some() || self.rows.iter().any(|r| r.public)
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
    fn refresh_interval_is_clamped_to_one_to_two_seconds() {
        let s = Duration::from_secs;
        assert!(!refresh_due(Duration::from_millis(900), s(1)));
        assert!(refresh_due(s(1), s(1)));
        // A too-long interval is capped at 2 s, a too-short one raised to 1 s.
        assert!(refresh_due(s(2), s(10)));
        assert!(!refresh_due(Duration::from_millis(500), Duration::ZERO));
    }
}
