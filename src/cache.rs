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

/// The variable the runner reads the cache service address from. runpool sets it on the runner
/// container to the pool's own cache server.
const RESULTS_URL_VAR: &str = "ACTIONS_RESULTS_URL";

/// Same length as [`RESULTS_URL_VAR`], so a byte-for-byte replacement keeps every offset. The
/// runner still receives its own address under this name; only the name it looks up changes.
const RESULTS_URL_ALIAS: &str = "RUNPOOL_RESULTS_URL";

/// Where a runner container's own start is looked for. Custom images must start `run.sh` too.
const RUNNER_ROOT: &str = "/actions-runner";
const RUNNER_ENTRYPOINT: &str = "/actions-runner/run.sh";
const JOB_HOOK_PATH: &str = "/tmp/runpool-job-started.sh";

/// The line the start script prints for `runpool` to read from the container's output.
const REPORT_PREFIX: &str = "runpool: results-url-replaced ";

/// The address runners use for `pool`'s cache server.
pub fn results_url(cfg: &CacheConfig, pool: &str) -> String {
    format!("http://{}:{}/", container_name(pool), cfg.port)
}

/// `sed`/`grep -P` text matching `s` as UTF-16LE, which is how the runner stores its strings.
fn utf16le_pattern(s: &str) -> String {
    s.encode_utf16()
        .flat_map(u16::to_le_bytes)
        .map(|b| format!("\\x{b:02x}"))
        .collect()
}

/// A POSIX shell script that runs before the runner and ends in `exec "$@"`.
///
/// It replaces every UTF-16 `ACTIONS_RESULTS_URL` in each `Runner.Worker.dll` under `root` with
/// the alias, prints how many it replaced (`REPORT_PREFIX`), and when that is 0 points the
/// runner's job-started hook at `hook` so the job log carries a warning. Nothing here knows a
/// runner version or a file hash: it counts occurrences of the string, so a new runner works the
/// same, and a runner that dropped the string is reported as 0 instead of failing the job.
pub fn start_script(root: &str, hook: &str) -> String {
    let from = utf16le_pattern(RESULTS_URL_VAR);
    let to = utf16le_pattern(RESULTS_URL_ALIAS);
    format!(
        r#"n=0
for f in $(find '{root}' -name Runner.Worker.dll 2>/dev/null); do
  c=$(LC_ALL=C grep -aoP '{from}' "$f" | wc -l)
  if [ "$c" -gt 0 ] && LC_ALL=C sed -i 's/{from}/{to}/g' "$f"; then n=$((n+c)); fi
done
echo "{REPORT_PREFIX}$n"
if [ "$n" -eq 0 ]; then
  printf '%s
' '#!/bin/sh' 'echo "::warning::runpool: the runner no longer contains {RESULTS_URL_VAR}, so actions/cache cannot reach the pool cache server"' > '{hook}'
  chmod +x '{hook}'
  export ACTIONS_RUNNER_HOOK_JOB_STARTED='{hook}'
fi
exec "$@"
"#
    )
}

/// The count in a line of the start script's output, when it is the report line.
pub fn parse_report(line: &str) -> Option<u32> {
    line.strip_prefix(REPORT_PREFIX)?.trim().parse().ok()
}

/// Make a runner container start through [`start_script`] and talk to the cache server.
/// Returns the `run` arguments and the command to use in place of `extra` and `command`.
pub fn route_runner(
    cfg: &CacheConfig,
    pool: &str,
    extra: Vec<String>,
    command: Option<&[String]>,
) -> (Vec<String>, Vec<String>) {
    let mut entrypoint = RUNNER_ENTRYPOINT.to_string();
    let mut args = Vec::new();
    let mut it = extra.into_iter();
    while let Some(a) = it.next() {
        if a == "--entrypoint" {
            entrypoint = it.next().unwrap_or(entrypoint);
        } else if let Some(v) = a.strip_prefix("--entrypoint=") {
            entrypoint = v.to_string();
        } else {
            args.push(a);
        }
    }
    args.extend([
        "-e".to_string(),
        format!("{RESULTS_URL_VAR}={}", results_url(cfg, pool)),
        "--entrypoint".to_string(),
        "/bin/sh".to_string(),
    ]);
    let mut cmd = vec![
        "-c".to_string(),
        start_script(RUNNER_ROOT, JOB_HOOK_PATH),
        "runpool-start".to_string(),
        entrypoint,
    ];
    cmd.extend(command.unwrap_or_default().iter().cloned());
    (args, cmd)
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
        assert!(has(&format!(
            "API_BASE_URL=http://{}:3000",
            container_name("a/b")
        )));
        assert!(has("/d:/data"));
        assert_eq!(a.last().unwrap(), "srv");
        assert!(!a
            .iter()
            .any(|x| x.contains("host-gateway") || x.contains("host.containers")));
    }

    #[test]
    fn the_server_joins_its_own_repositorys_network() {
        let a = run_args(&cfg(), "srv", "a/b", Path::new("/d"));
        let network = crate::wall::network_name("a/b");
        assert!(
            a.windows(2)
                .any(|w| w == ["--network".to_string(), network.clone()]),
            "{a:?}"
        );
    }

    /// `a-b/c` and `a/b-c` read the same once the slash is gone; sharing a name would let one
    /// repository's jobs read the other's cache, and starting one server would remove the other.
    #[test]
    fn repositories_that_differ_only_in_where_the_slash_is_share_nothing() {
        let (c, s) = (cfg(), Path::new("/state"));
        assert_ne!(container_name("a-b/c"), container_name("a/b-c"));
        assert_ne!(data_dir(&c, s, "a-b/c"), data_dir(&c, s, "a/b-c"));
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

    /// Run the start script against `root` and give back what it printed and what the command
    /// it hands over to (`echo`) saw as the job-started hook.
    ///
    /// Linux only: the script runs in a Linux runner container and needs GNU `grep -P` and
    /// `sed`; macOS's BSD tools lack `-P`, so the count there is 0.
    #[cfg(target_os = "linux")]
    fn run_script(root: &Path, hook: &Path) -> (u32, String, String) {
        let script = start_script(root.to_str().unwrap(), hook.to_str().unwrap());
        let out = crate::proc::command("sh")
            .args([
                "-c",
                &script,
                "x",
                "sh",
                "-c",
                "echo hook=$ACTIONS_RUNNER_HOOK_JOB_STARTED",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let text = String::from_utf8(out.stdout).unwrap();
        let mut lines = text.lines();
        let count = parse_report(lines.next().unwrap()).expect("a report line");
        let hook_line = lines.next().unwrap().to_string();
        (
            count,
            hook_line,
            std::fs::read_to_string(hook).unwrap_or_default(),
        )
    }

    #[cfg(target_os = "linux")]
    fn utf16(s: &str) -> Vec<u8> {
        s.encode_utf16().flat_map(u16::to_le_bytes).collect()
    }

    /// A stand-in for a worker dll: arbitrary bytes around the given UTF-16 strings.
    #[cfg(target_os = "linux")]
    fn fake_dll(parts: &[&[u8]]) -> Vec<u8> {
        parts.join(&0xffu8)
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn every_occurrence_is_replaced_and_counted_and_nothing_else_changes() {
        let d = tempfile::tempdir().unwrap();
        let bin = d.path().join("bin.2.999.0");
        std::fs::create_dir_all(&bin).unwrap();
        let dll = bin.join("Runner.Worker.dll");
        let other = utf16("ACTIONS_CACHE_URL");
        let longer = utf16("ACTIONS_RESULTS_URL_X");
        let from = utf16(RESULTS_URL_VAR);
        let to = utf16(RESULTS_URL_ALIAS);
        std::fs::write(
            &dll,
            fake_dll(&[b"MZ\x00\x90", &from, &other, b"tail", &from, &[0, 1, 2]]),
        )
        .unwrap();
        let (n, hook_line, hook) = run_script(d.path(), &d.path().join("hook.sh"));
        assert_eq!(n, 2);
        assert_eq!(hook_line, "hook=");
        assert_eq!(hook, "");
        assert_eq!(
            std::fs::read(&dll).unwrap(),
            fake_dll(&[b"MZ\x00\x90", &to, &other, b"tail", &to, &[0, 1, 2]])
        );
        // A name that merely begins with the variable is the runner's own business, not ours:
        // it is counted like any occurrence, because only the string is looked at.
        std::fs::write(&dll, fake_dll(&[&longer])).unwrap();
        assert_eq!(run_script(d.path(), &d.path().join("hook.sh")).0, 1);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_count_does_not_depend_on_the_runner_version() {
        let from = utf16(RESULTS_URL_VAR);
        for dir in ["bin.2.311.0", "bin.2.339.0", "bin", "bin.9.0.0/nested"] {
            let d = tempfile::tempdir().unwrap();
            let bin = d.path().join(dir);
            std::fs::create_dir_all(&bin).unwrap();
            let pad = vec![7u8; dir.len() * 13];
            std::fs::write(
                bin.join("Runner.Worker.dll"),
                fake_dll(&[&pad, &from, &pad]),
            )
            .unwrap();
            assert_eq!(run_script(d.path(), &d.path().join("h.sh")).0, 1, "{dir}");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn zero_replacements_report_zero_and_leave_a_job_warning_hook() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(
            d.path().join("Runner.Worker.dll"),
            fake_dll(&[b"MZ", &utf16("ACTIONS_CACHE_URL")]),
        )
        .unwrap();
        let hook = d.path().join("hook.sh");
        let (n, hook_line, body) = run_script(d.path(), &hook);
        assert_eq!(n, 0);
        assert_eq!(hook_line, format!("hook={}", hook.display()));
        assert!(body.contains("::warning::"), "{body}");
        // No dll at all is the same state, and the job still starts.
        let empty = tempfile::tempdir().unwrap();
        assert_eq!(run_script(empty.path(), &empty.path().join("h.sh")).0, 0);
    }

    #[test]
    fn the_alias_is_as_long_as_the_name_it_replaces() {
        assert_eq!(RESULTS_URL_VAR.len(), RESULTS_URL_ALIAS.len());
        assert_eq!(utf16le_pattern("A"), "\\x41\\x00");
    }

    #[test]
    fn the_report_line_is_read_and_other_lines_are_not() {
        assert_eq!(parse_report("runpool: results-url-replaced 3"), Some(3));
        assert_eq!(parse_report("runpool: results-url-replaced 0"), Some(0));
        assert_eq!(parse_report("Listening for Jobs"), None);
    }

    #[test]
    fn a_runner_starts_through_the_script_and_gets_the_cache_address() {
        let c = cfg();
        let extra = vec![
            "--entrypoint".to_string(),
            "/x/run".into(),
            "--cpus=2".into(),
        ];
        let (args, cmd) = route_runner(&c, "a/b", extra, Some(&["--once".to_string()]));
        assert!(args.windows(2).any(|w| w
            == [
                "-e".to_string(),
                format!("ACTIONS_RESULTS_URL=http://{}:3000/", container_name("a/b")),
            ]));
        assert!(args.windows(2).any(|w| w == ["--entrypoint", "/bin/sh"]));
        assert!(args.contains(&"--cpus=2".to_string()));
        assert!(!args.contains(&"/x/run".to_string()));
        assert_eq!(&cmd[2..], ["runpool-start", "/x/run", "--once"]);
        let (_, cmd) = route_runner(&c, "a/b", vec![], None);
        assert_eq!(&cmd[2..], ["runpool-start", "/actions-runner/run.sh"]);
    }
}
