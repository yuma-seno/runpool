//! Where a repository's GitHub token comes from. Values are only ever handed to the GitHub
//! client; nothing here logs or serializes them.

use crate::config::RepoConfig;
use anyhow::Result;

pub trait TokenProvider: Send + Sync {
    fn token(&self, repo: &RepoConfig) -> Result<String>;
}

/// Reads the environment variable named by the repo's `token_env`.
pub struct EnvTokenProvider;

impl TokenProvider for EnvTokenProvider {
    fn token(&self, repo: &RepoConfig) -> Result<String> {
        crate::github::read_token(&repo.token_env)
    }
}
