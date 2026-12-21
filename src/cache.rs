//! The Actions cache server container that runs beside a pool, on a network its runners join.
//! Runners reach it by container name, so no host-gateway address is involved.

use crate::config::{CacheConfig, RepoConfig};
use crate::engine::{Engine, POOL_LABEL};
use crate::pool::sanitize;
use crate::proc::tokio_command;
use anyhow::{bail, Result};
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// The network shared by every cache server and the runners that use it.
pub const NETWORK: &str = "runpool-cache";

/// Where the server keeps its data inside the container.
const DATA_MOUNT: &str = "/data";

const GIB: u64 = 1024 * 1024 * 1024;

/// The cache settings of `repo` when a server is to be started (an image is configured).
pub fn enabled(repo: &RepoConfig) -> Option<(&CacheConfig, &str)> {
    let c = repo.cache.as_ref()?;
    Some((c, c.image.as_deref()?))
}

pub fn container_name(pool: &str) -> String {
    format!("runpool-cache-{}", sanitize(pool))
}

/// Default host folder: one per pool under the state directory, so pools never share data.
pub fn data_dir(cfg: &CacheConfig, state_dir: &Path, pool: &str) -> PathBuf {
    cfg.dir
        .clone()
        .unwrap_or_else(|| state_dir.join("cache").join(sanitize(pool)))
}

/// `run` arguments. The limits are the server's own settings, so it does the cleaning.
pub fn run_args(cfg: &CacheConfig, image: &str, pool: &str, dir: &Path) -> Vec<String> {
    let name = container_name(pool);
    let env = |k: &str, v: String| ["-e".to_string(), format!("{k}={v}")];
    let mut a: Vec<String> = vec![
        "run".into(),
        "-d".into(),
        "--restart".into(),
        "unless-stopped".into(),
        "--name".into(),
        name.clone(),
        "--label".into(),
        format!("{POOL_LABEL}={pool}"),
        "--network".into(),
        NETWORK.into(),
        "-v".into(),
        format!("{}:{DATA_MOUNT}", dir.display()),
    ];
    a.extend(env("API_BASE_URL", format!("http://{name}:{}", cfg.port)));
    a.extend(env("PORT", cfg.port.to_string()));
    a.extend(env(
        "STORAGE_FILESYSTEM_PATH",
        format!("{DATA_MOUNT}/storage"),
    ));
    a.extend(env("DB_SQLITE_PATH", format!("{DATA_MOUNT}/sqlite.db")));
    a.extend(env(
        "CACHE_MAX_SIZE_BYTES",
        (cfg.max_size_gb * GIB).to_string(),
    ));
    a.extend(env(
        "CACHE_CLEANUP_OLDER_THAN_DAYS",
        cfg.cleanup_days.to_string(),
    ));
    a.push(image.into());
    a
}

impl Engine {
    async fn quiet(&self, args: &[&str]) -> Result<std::process::Output> {
        Ok(tokio_command(self.bin())
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await?)
    }

    async fn ensure_network(&self) -> Result<()> {
        if self
            .quiet(&["network", "inspect", NETWORK])
            .await?
            .status
            .success()
        {
            return Ok(());
        }
        let out = self.quiet(&["network", "create", NETWORK]).await?;
        // Pools start concurrently: another may have created it between our inspect and create.
        let exists_now = !out.status.success()
            && self
                .quiet(&["network", "inspect", NETWORK])
                .await?
                .status
                .success();
        if !network_ready(out.status.success(), exists_now) {
            bail!(
                "cannot create network {NETWORK}: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(())
    }

    /// Start the pool's cache server, replacing a leftover container of the same name.
    pub async fn start_cache(
        &self,
        cfg: &CacheConfig,
        image: &str,
        pool: &str,
        dir: &Path,
    ) -> Result<()> {
        std::fs::create_dir_all(dir)?;
        self.ensure_network().await?;
        let name = container_name(pool);
        let _ = self.quiet(&["rm", "-f", &name]).await;
        let args = run_args(cfg, image, pool, dir);
        let out = tokio_command(self.bin())
            .args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await?;
        if !out.status.success() {
            bail!(
                "cannot start cache server {name}: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(())
    }

    pub async fn stop_cache(&self, pool: &str) {
        let _ = self.quiet(&["rm", "-f", &container_name(pool)]).await;
    }
}

/// A failed `network create` is harmless when the network exists afterwards (lost a race).
fn network_ready(created: bool, exists_after_failure: bool) -> bool {
    created || exists_after_failure
}

/// Whether the engine reports `pool`'s cache server as running; any failure counts as not running.
pub async fn running(bin: &str, pool: &str) -> bool {
    let out = tokio_command(bin)
        .args(["inspect", "-f", "{{.State.Running}}", &container_name(pool)])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .await;
    matches!(out, Ok(o) if o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "true")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> CacheConfig {
        crate::config::Config::parse("[[repo]]\nrepo = \"a/b\"\n[repo.cache]\nimage = \"srv\"\n")
            .unwrap()
            .repos[0]
            .cache
            .clone()
            .unwrap()
    }

    #[test]
    fn the_server_gets_the_default_limits_and_a_name_the_runners_can_resolve() {
        let c = cfg();
        let a = run_args(&c, "srv", "a/b", Path::new("/d"));
        let has = |s: &str| a.iter().any(|x| x == s);
        assert!(has("CACHE_MAX_SIZE_BYTES=10737418240"));
        assert!(has("CACHE_CLEANUP_OLDER_THAN_DAYS=7"));
        assert!(has("API_BASE_URL=http://runpool-cache-a-b:3000"));
        assert!(has("/d:/data"));
        assert_eq!(a.last().unwrap(), "srv");
        assert!(!a
            .iter()
            .any(|x| x.contains("host-gateway") || x.contains("host.containers")));
    }

    #[test]
    fn each_repo_gets_its_own_folder_unless_one_is_configured() {
        let c = cfg();
        let s = Path::new("/state");
        assert_ne!(data_dir(&c, s, "a/b"), data_dir(&c, s, "a/c"));
        let set = CacheConfig {
            dir: Some("/x".into()),
            ..c
        };
        assert_eq!(data_dir(&set, s, "a/b"), PathBuf::from("/x"));
    }

    #[test]
    fn a_failed_create_is_fine_only_when_the_network_exists_after_it() {
        assert!(network_ready(true, false));
        assert!(network_ready(false, true));
        assert!(!network_ready(false, false));
    }

    #[test]
    fn no_image_means_no_server() {
        let r = crate::config::Config::parse("[[repo]]\nrepo = \"a/b\"\n[repo.cache]\n").unwrap();
        assert!(enabled(&r.repos[0]).is_none());
    }
}
