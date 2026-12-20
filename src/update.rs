//! `runpool update`: fetch the latest release, check it against `SHA256SUMS`, stop the
//! resident process, swap the executable and run `install` again from the new version.

use crate::install;
use anyhow::{anyhow, bail, Context, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::path::{Path, PathBuf};

const LATEST_URL: &str = "https://api.github.com/repos/yuma-seno/runpool/releases/latest";
/// Replaces [`LATEST_URL`]: the address of a document shaped like GitHub's `releases/latest`
/// answer (`tag_name`, `assets[].name`, `assets[].browser_download_url`).
const URL_ENV: &str = "RUNPOOL_RELEASE_URL";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

/// `major.minor.patch` with an optional pre-release; a leading `v` is allowed.
#[derive(Debug, PartialEq, Eq)]
struct Version {
    core: [u64; 3],
    pre: Option<String>,
}

impl Version {
    fn parse(s: &str) -> Result<Self> {
        let s = s.trim().trim_start_matches('v');
        let (core, pre) = match s.split_once('-') {
            Some((c, p)) => (c, Some(p.to_string())),
            None => (s, None),
        };
        let nums = core
            .split('.')
            .map(|n| n.parse::<u64>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| anyhow!("{s:?} is not a version"))?;
        let core: [u64; 3] = nums
            .try_into()
            .map_err(|_| anyhow!("{s:?} is not major.minor.patch"))?;
        Ok(Self { core, pre })
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.core.cmp(&other.core).then_with(|| {
            // A pre-release sorts before the release it leads up to.
            match (&self.pre, &other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            }
        })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Whether `latest` is a newer version than `current`.
fn is_newer(latest: &str, current: &str) -> Result<bool> {
    Ok(Version::parse(latest)? > Version::parse(current)?)
}

/// The release target this binary was built for; Linux is always the static musl build.
fn target() -> Result<&'static str> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Ok("x86_64-pc-windows-msvc")
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Ok("aarch64-apple-darwin")
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        Ok("x86_64-apple-darwin")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Ok("x86_64-unknown-linux-musl")
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        Ok("aarch64-unknown-linux-musl")
    } else {
        bail!("no release is published for this platform")
    }
}

fn archive_name(tag: &str) -> Result<String> {
    let ext = if cfg!(windows) { "zip" } else { "tar.gz" };
    Ok(format!("runpool-{tag}-{}.{ext}", target()?))
}

/// Check `data` against the `file_name` entry of a `sha256sum` listing.
fn verify_sha256(data: &[u8], sums: &str, file_name: &str) -> Result<()> {
    let expected = sums
        .lines()
        .filter_map(|l| l.split_once(char::is_whitespace))
        .find(|(_, name)| name.trim().trim_start_matches('*') == file_name)
        .map(|(hash, _)| hash.trim().to_ascii_lowercase())
        .ok_or_else(|| anyhow!("SHA256SUMS has no entry for {file_name}"))?;
    let actual = format!("{:x}", Sha256::digest(data));
    if actual != expected {
        bail!("SHA-256 of {file_name} is {actual}, SHA256SUMS says {expected}");
    }
    Ok(())
}

async fn get(client: &reqwest::Client, url: &str) -> Result<reqwest::Response> {
    client
        .get(url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .with_context(|| format!("cannot fetch {url}"))
}

fn extract(archive: &Path, into: &Path) -> Result<()> {
    let status = crate::proc::command("tar")
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(into)
        .status()
        .context("cannot run `tar`")?;
    if !status.success() {
        bail!("`tar` could not extract {}", archive.display());
    }
    Ok(())
}

/// Download the release for this platform, verify it and return the new executable.
async fn fetch(client: &reqwest::Client, release: &Release, dir: &Path) -> Result<PathBuf> {
    let name = archive_name(&release.tag_name)?;
    let url_of = |n: &str| {
        release
            .assets
            .iter()
            .find(|a| a.name == n)
            .map(|a| a.browser_download_url.clone())
            .ok_or_else(|| anyhow!("release {} has no asset {n}", release.tag_name))
    };
    let archive = get(client, &url_of(&name)?).await?.bytes().await?;
    let sums = get(client, &url_of("SHA256SUMS")?).await?.text().await?;
    verify_sha256(&archive, &sums, &name)?;
    let archive_path = dir.join(&name);
    std::fs::write(&archive_path, &archive)?;
    extract(&archive_path, dir)?;
    let bin = dir
        .join(name.trim_end_matches(".tar.gz").trim_end_matches(".zip"))
        .join(install::EXE_NAME);
    if !bin.is_file() {
        bail!("{name} does not contain {}", install::EXE_NAME);
    }
    Ok(bin)
}

pub async fn run(check: bool, json: bool) -> Result<(Value, String)> {
    let current = env!("CARGO_PKG_VERSION");
    let url = std::env::var(URL_ENV).unwrap_or_else(|_| LATEST_URL.to_string());
    let client = reqwest::Client::builder()
        .user_agent(concat!("runpool/", env!("CARGO_PKG_VERSION")))
        .build()?;
    let release: Release = get(&client, &url).await?.json().await?;
    let latest = release.tag_name.trim_start_matches('v').to_string();
    let newer = is_newer(&latest, current)?;
    let v =
        json!({"current": current, "latest": latest, "update_available": newer, "updated": false});
    if !newer {
        return Ok((v, format!("runpool {current} is up to date")));
    }
    if check {
        return Ok((
            v,
            format!("runpool {latest} is available (this is {current}); run `runpool update`"),
        ));
    }

    let me = std::env::current_exe().context("cannot locate this executable")?;
    let tmp = tempfile::tempdir()?;
    let new_bin = fetch(&client, &release, tmp.path()).await?;

    // Drain first: the runners finish their jobs before the executable is swapped.
    if !install::run_child(&me, &["service", "stop"], json)? {
        eprintln!("warning: `service stop` failed; continuing");
    }
    self_replace::self_replace(&new_bin).context("cannot replace the executable")?;
    // `install` registers and starts the resident process from the new version.
    if !install::run_child(&me, &["install"], json)? {
        bail!("the new version was put in place but its `install` failed");
    }
    let mut v = v;
    v["updated"] = json!(true);
    Ok((v, format!("updated runpool {current} -> {latest}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_version_is_not_newer() {
        assert!(!is_newer("0.3.0", "0.3.0").unwrap());
        assert!(!is_newer("v0.3.0", "0.3.0").unwrap());
    }

    #[test]
    fn a_higher_version_is_newer_and_a_lower_one_is_not() {
        assert!(is_newer("0.4.0", "0.3.0").unwrap());
        assert!(is_newer("1.0.0", "0.9.9").unwrap());
        assert!(!is_newer("0.2.9", "0.3.0").unwrap());
    }

    #[test]
    fn versions_compare_numerically_not_as_text() {
        assert!(is_newer("0.10.0", "0.9.0").unwrap());
    }

    #[test]
    fn a_pre_release_is_older_than_its_release() {
        assert!(is_newer("0.4.0", "0.4.0-rc.1").unwrap());
        assert!(!is_newer("0.4.0-rc.1", "0.4.0").unwrap());
    }

    #[test]
    fn a_malformed_version_is_an_error() {
        assert!(is_newer("latest", "0.3.0").is_err());
        assert!(is_newer("1.2", "0.3.0").is_err());
    }

    const DATA: &[u8] = b"hello\n";
    // sha256 of "hello\n"
    const HASH: &str = "5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03";

    #[test]
    fn sha256sums_accepts_the_matching_hash() {
        let sums = format!("{}  other.tar.gz\n{HASH}  a.tar.gz\n", "0".repeat(64));
        verify_sha256(DATA, &sums, "a.tar.gz").unwrap();
        // `sha256sum --binary` writes `*name`.
        verify_sha256(DATA, &format!("{HASH} *a.tar.gz\n"), "a.tar.gz").unwrap();
    }

    #[test]
    fn sha256sums_rejects_a_different_hash() {
        let sums = format!("{HASH}  a.tar.gz\n");
        let err = verify_sha256(b"tampered", &sums, "a.tar.gz").unwrap_err();
        assert!(err.to_string().contains("SHA-256"), "{err}");
    }

    #[test]
    fn sha256sums_rejects_a_missing_entry() {
        let sums = format!("{HASH}  other.tar.gz\n");
        assert!(verify_sha256(DATA, &sums, "a.tar.gz").is_err());
    }
}
