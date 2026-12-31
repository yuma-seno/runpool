//! Minimal GitHub REST client for self-hosted runner registration (JIT config).

use anyhow::{bail, Context, Result};
use reqwest::{header, Response, StatusCode};
use serde::Deserialize;
use serde_json::json;
use std::fmt;
use std::time::Duration;

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub body: String,
    pub retry_after: Option<Duration>,
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "GitHub API error {}: {}", self.status, self.body.trim())
    }
}
impl std::error::Error for ApiError {}

#[derive(Debug, Deserialize)]
pub struct JitResponse {
    pub runner: RunnerInfo,
    pub encoded_jit_config: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RunnerInfo {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub busy: bool,
}

#[derive(Debug, Deserialize)]
struct RunnerList {
    runners: Vec<RunnerInfo>,
}

pub struct GitHub {
    http: reqwest::Client,
    base: String,
    scope: String,
    token: String,
}

impl GitHub {
    pub fn new(api_url: &str, scope: String, token: String) -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent(concat!("runpool/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(30))
            .build()?;
        Ok(Self {
            http,
            base: api_url.trim_end_matches('/').to_string(),
            scope,
            token,
        })
    }

    fn url(&self, tail: &str) -> String {
        format!("{}/{}/actions/runners{}", self.base, self.scope, tail)
    }

    fn req(&self, method: reqwest::Method, url: String) -> reqwest::RequestBuilder {
        self.http
            .request(method, url)
            .bearer_auth(&self.token)
            .header(header::ACCEPT, "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
    }

    async fn check(resp: Response) -> Result<Response> {
        if resp.status().is_success() {
            return Ok(resp);
        }
        let status = resp.status();
        let h = resp.headers();
        let mut retry_after = h
            .get(header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok())
            .map(Duration::from_secs);
        if retry_after.is_none()
            && h.get("x-ratelimit-remaining").and_then(|v| v.to_str().ok()) == Some("0")
        {
            let reset = h
                .get("x-ratelimit-reset")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok());
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            retry_after = reset.map(|r| Duration::from_secs(r.saturating_sub(now) + 1));
        }
        let body = resp.text().await.unwrap_or_default();
        Err(ApiError {
            status,
            body,
            retry_after,
        }
        .into())
    }

    /// `POST .../actions/runners/generate-jitconfig`
    pub async fn generate_jit(
        &self,
        name: &str,
        labels: &[String],
        group: u64,
    ) -> Result<JitResponse> {
        let body = json!({ "name": name, "runner_group_id": group, "labels": labels, "work_folder": "_work" });
        let resp = self
            .req(reqwest::Method::POST, self.url("/generate-jitconfig"))
            .json(&body)
            .send()
            .await
            .context("generate-jitconfig request failed")?;
        let resp = Self::check(resp).await?;
        resp.json::<JitResponse>()
            .await
            .context("unexpected generate-jitconfig response")
    }

    /// A public repository this scope's runners could take jobs from, if there is one. An
    /// error means it could not be established, which is not the same as there being none.
    pub async fn public_repo(&self) -> Result<Option<String>> {
        if let Some(name) = self.scope.strip_prefix("repos/") {
            let v = self
                .get_json(format!("{}/{}", self.base, self.scope))
                .await?;
            return match v["private"].as_bool() {
                Some(true) => Ok(None),
                Some(false) => Ok(Some(name.to_string())),
                None => bail!("GitHub did not say whether {name} is private"),
            };
        }
        for page in 1..=100 {
            let v = self
                .get_json(format!(
                    "{}/{}/repos?type=public&per_page=100&page={page}",
                    self.base, self.scope
                ))
                .await?;
            let list = v.as_array().context("unexpected repository list")?;
            for r in list {
                let name = r["full_name"].as_str().unwrap_or("a repository");
                match r["private"].as_bool() {
                    Some(true) => {}
                    Some(false) => return Ok(Some(name.to_string())),
                    None => bail!("GitHub did not say whether {name} is private"),
                }
            }
            if list.len() < 100 {
                return Ok(None);
            }
        }
        bail!("too many repositories to look through")
    }

    async fn get_json(&self, url: String) -> Result<serde_json::Value> {
        let resp = self.req(reqwest::Method::GET, url).send().await?;
        Ok(Self::check(resp).await?.json().await?)
    }

    pub async fn get_runner(&self, id: u64) -> Result<RunnerInfo> {
        let resp = self
            .req(reqwest::Method::GET, self.url(&format!("/{id}")))
            .send()
            .await?;
        Ok(Self::check(resp).await?.json().await?)
    }

    /// Deleting a runner that is already gone (404) is not an error.
    pub async fn delete_runner(&self, id: u64) -> Result<()> {
        let resp = self
            .req(reqwest::Method::DELETE, self.url(&format!("/{id}")))
            .send()
            .await?;
        match Self::check(resp).await {
            Ok(_) => Ok(()),
            Err(e) => match e.downcast_ref::<ApiError>() {
                Some(a) if a.status == StatusCode::NOT_FOUND => Ok(()),
                _ => Err(e),
            },
        }
    }

    pub async fn list_runners(&self) -> Result<Vec<RunnerInfo>> {
        let mut out = vec![];
        for page in 1..=10 {
            let resp = self
                .req(
                    reqwest::Method::GET,
                    self.url(&format!("?per_page=100&page={page}")),
                )
                .send()
                .await?;
            let list: RunnerList = Self::check(resp).await?.json().await?;
            let n = list.runners.len();
            out.extend(list.runners);
            if n < 100 {
                break;
            }
        }
        Ok(out)
    }
}

pub fn retry_after_of(err: &anyhow::Error) -> Option<Duration> {
    err.downcast_ref::<ApiError>().and_then(|a| a.retry_after)
}

/// A GitHub stand-in: answers the visibility questions, records every request and refuses
/// registration.
#[cfg(test)]
pub(crate) mod fake {
    use super::GitHub;
    use crate::config::RepoConfig;
    use axum::http::{StatusCode, Uri};
    use axum::response::IntoResponse;
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Copy)]
    pub enum Visibility {
        Private,
        Public,
        /// The lookup is refused.
        Error,
        /// The lookup succeeds but does not say.
        Unreadable,
    }

    pub struct FakeGitHub {
        url: String,
        seen: Arc<Mutex<Vec<String>>>,
    }

    impl FakeGitHub {
        pub async fn start(answer: Visibility) -> Self {
            Self::serve(answer, false).await
        }

        /// A private repository that also hands out JIT runner configurations.
        #[cfg(unix)]
        pub async fn registering() -> Self {
            Self::serve(Visibility::Private, true).await
        }

        async fn serve(answer: Visibility, registers: bool) -> Self {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let url = format!("http://{}", listener.local_addr().unwrap());
            let seen: Arc<Mutex<Vec<String>>> = Arc::default();
            let log = seen.clone();
            let app = axum::Router::new().fallback(move |method: axum::http::Method, uri: Uri| {
                let log = log.clone();
                async move {
                    log.lock().unwrap().push(format!("{method} {}", uri.path()));
                    let org_list =
                        uri.path().starts_with("/orgs/") && uri.path().ends_with("/repos");
                    if registers && uri.path().ends_with("/generate-jitconfig") {
                        return axum::Json(json!({
                            "runner": {"id": 1, "name": "r"},
                            "encoded_jit_config": "abc==",
                        }))
                        .into_response();
                    }
                    if registers && method == "GET" && uri.path().ends_with("/actions/runners/1") {
                        return axum::Json(json!({
                            "id": 1, "name": "r", "status": "online", "busy": true,
                        }))
                        .into_response();
                    }
                    if uri.path().contains("/actions/runners") {
                        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
                    }
                    let body = match (answer, org_list) {
                        (Visibility::Error, _) => return StatusCode::NOT_FOUND.into_response(),
                        (Visibility::Unreadable, _) => json!({}),
                        (Visibility::Private, true) => json!([]),
                        (Visibility::Public, true) => {
                            json!([{"full_name": "acme/open", "private": false}])
                        }
                        (Visibility::Private, false) => json!({"private": true}),
                        (Visibility::Public, false) => json!({"private": false}),
                    };
                    axum::Json(body).into_response()
                }
            });
            tokio::spawn(async move { axum::serve(listener, app).await });
            Self { url, seen }
        }

        pub fn client(&self, repo: &RepoConfig) -> GitHub {
            GitHub::new(&self.url, repo.scope().unwrap(), "t".into()).unwrap()
        }

        /// `METHOD /path` of each request so far.
        pub fn requests(&self) -> Vec<String> {
            self.seen.lock().unwrap().clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_jit_response() {
        let j = r#"{"runner":{"id":23,"name":"r1","os":"unknown","status":"offline","busy":false,"labels":[]},"encoded_jit_config":"abc=="}"#;
        let r: JitResponse = serde_json::from_str(j).unwrap();
        assert_eq!(r.runner.id, 23);
        assert_eq!(r.encoded_jit_config, "abc==");
    }

    #[test]
    fn url_building() {
        let g = GitHub::new("https://api.github.com/", "repos/a/b".into(), "t".into()).unwrap();
        assert_eq!(
            g.url("/generate-jitconfig"),
            "https://api.github.com/repos/a/b/actions/runners/generate-jitconfig"
        );
    }
}
