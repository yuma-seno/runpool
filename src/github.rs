//! Minimal GitHub REST client for self-hosted runner registration (JIT config).

use anyhow::{anyhow, bail, Context, Result};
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

pub fn read_token(env_name: &str) -> Result<String> {
    match std::env::var(env_name) {
        Ok(t) if !t.trim().is_empty() => Ok(t.trim().to_string()),
        Ok(_) => bail!("environment variable {env_name} is empty"),
        Err(_) => Err(anyhow!(
            "environment variable {env_name} is not set (put your Fine-grained PAT there)"
        )),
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
