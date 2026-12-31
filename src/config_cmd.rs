//! `runpool config get|set|path|validate`.
//!
//! Keys are dotted: `engine`, `state_file`, `backoff.min_secs`, and
//! `repo.<owner/name or org>.<field>` for a `[[repo]]` entry (the field is what follows the
//! last dot, so repository names may contain dots).

use crate::cmds::load_config;
use crate::config::{write_atomic, Config};
use crate::output::{CliError, Outcome, EXIT_BAD_ARGS, EXIT_FAILURE};
use clap::Subcommand;
use serde_json::{json, Value};
use std::path::Path;

#[derive(Subcommand)]
pub enum ConfigCmd {
    /// Print a value (or the whole configuration), defaults included.
    Get {
        /// e.g. `engine`, `backoff.min_secs`, `repo.owner/name.size`; omit for everything.
        key: Option<String>,
    },
    /// Set a value in the file. VALUE is read as TOML (`3`, `true`, `["a","b"]`), else as a
    /// string. Comments in the file are not kept. Setting the current value changes nothing.
    Set {
        key: String,
        value: String,
        /// Validate and report the change without writing it.
        #[arg(long)]
        dry_run: bool,
    },
    /// Print the path of the configuration file.
    Path,
    /// Check the file parses and passes validation (invalid: exit 2).
    Validate,
}

pub fn run(cmd: ConfigCmd, path: &Path) -> Result<Outcome, CliError> {
    match cmd {
        ConfigCmd::Path => Ok(Outcome::ok(
            json!({"path": path, "exists": path.exists()}),
            path.display().to_string(),
        )),
        ConfigCmd::Validate => {
            let cfg = load_config(path)?;
            for r in cfg.repos.iter().filter(|r| r.enabled) {
                crate::isolation::check_config(&cfg.engine, r).map_err(|e| {
                    CliError::new("invalid_config", EXIT_BAD_ARGS, format!("{e:#}"))
                })?;
            }
            Ok(Outcome::ok(
                json!({"valid": true, "path": path, "repos": cfg.repos.len()}),
                format!("{} is valid ({} repos)", path.display(), cfg.repos.len()),
            ))
        }
        ConfigCmd::Get { key } => get(path, key.as_deref()),
        ConfigCmd::Set {
            key,
            value,
            dry_run,
        } => set(path, &key, &value, dry_run),
    }
}

/// The serialized `[[repo]]` array is addressed as `repo.<id>`.
fn split_repo_key(key: &str) -> Option<Result<(&str, &str), CliError>> {
    let rest = key.strip_prefix("repo.")?;
    Some(rest.rsplit_once('.').ok_or_else(|| {
        CliError::bad_args(format!("`{key}` needs a field: repo.<owner/name>.<field>"))
    }))
}

fn get(path: &Path, key: Option<&str>) -> Result<Outcome, CliError> {
    let cfg = load_config(path)?;
    let all = serde_json::to_value(&cfg)
        .map_err(|e| CliError::new("failure", EXIT_FAILURE, e.to_string()))?;
    let Some(key) = key else {
        return Ok(Outcome::ok(
            json!({"config": all}),
            serde_json::to_string_pretty(&all).unwrap_or_default(),
        ));
    };
    let missing = || {
        CliError::not_found(format!("no such key or value: {key}"))
            .hint("run `runpool config get` to see the keys")
    };
    let found = match split_repo_key(key) {
        Some(split) => {
            let (id, field) = split?;
            all["repo"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|r| r["repo"] == id || r["org"] == id)
                .and_then(|r| r.get(field))
        }
        None => key.split('.').try_fold(&all, |v, seg| v.get(seg)),
    };
    let value = found.cloned().ok_or_else(missing)?;
    let human = match &value {
        Value::String(s) => s.clone(),
        v => v.to_string(),
    };
    Ok(Outcome::ok(json!({"key": key, "value": value}), human))
}

fn parse_value(raw: &str) -> toml::Value {
    toml::from_str::<toml::Table>(&format!("v = {raw}"))
        .ok()
        .and_then(|mut t| t.remove("v"))
        .unwrap_or_else(|| toml::Value::String(raw.to_string()))
}

fn invalid(e: impl std::fmt::Display) -> CliError {
    CliError::new("invalid_config", EXIT_BAD_ARGS, e.to_string()).hint("the file was not changed")
}

fn set(path: &Path, key: &str, raw: &str, dry_run: bool) -> Result<Outcome, CliError> {
    load_config(path)?;
    let text = std::fs::read_to_string(path)
        .map_err(|e| CliError::new("failure", EXIT_FAILURE, format!("{}: {e}", path.display())))?;
    let before: toml::Table = toml::from_str(&text).map_err(invalid)?;
    if before.contains_key("github") {
        return Err(CliError::new(
            "legacy_config",
            EXIT_BAD_ARGS,
            "this file uses the pre-0.2 single-repo layout, which `config set` does not edit",
        )
        .hint("rewrite it in the [[repo]] layout (see `runpool init`)"));
    }
    let value = parse_value(raw);
    let mut after = before.clone();
    match split_repo_key(key) {
        Some(split) => {
            let (id, field) = split?;
            let entry = after
                .get_mut("repo")
                .and_then(|r| r.as_array_mut())
                .into_iter()
                .flatten()
                .filter_map(|r| r.as_table_mut())
                .find(|t| {
                    [t.get("repo"), t.get("org")]
                        .into_iter()
                        .flatten()
                        .any(|v| v.as_str() == Some(id))
                })
                .ok_or_else(|| CliError::not_found(format!("no repo {id:?} is configured")))?;
            entry.insert(field.to_string(), value.clone());
        }
        None => {
            let mut segs: Vec<&str> = key.split('.').collect();
            let leaf = segs.pop().unwrap_or_default();
            let mut table = &mut after;
            for s in segs {
                table = table
                    .entry(s)
                    .or_insert_with(|| toml::Value::Table(Default::default()))
                    .as_table_mut()
                    .ok_or_else(|| {
                        CliError::bad_args(format!("`{s}` in `{key}` is not a table"))
                    })?;
            }
            table.insert(leaf.to_string(), value.clone());
        }
    }
    let changed = after != before;
    let new_text = toml::to_string_pretty(&after).map_err(invalid)?;
    // Deserializing is what rejects unknown keys and wrongly typed values.
    Config::parse(&new_text).map_err(|e| invalid(format!("{e:#}")))?;
    if changed && !dry_run {
        write_atomic(path, &new_text)
            .map_err(|e| CliError::new("failure", EXIT_FAILURE, format!("{e:#}")))?;
    }
    let value = serde_json::to_value(&value).unwrap_or(Value::Null);
    let verb = match (changed, dry_run) {
        (false, _) => "unchanged",
        (true, true) => "would change",
        (true, false) => "changed",
    };
    Ok(Outcome::ok(
        json!({"key": key, "value": value, "changed": changed, "dry_run": dry_run, "path": path}),
        format!("{key} = {value}: {verb}"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CFG: &str = "engine = \"auto\"\n\n[[repo]]\nrepo = \"a/b.c\"\nsize = 2\n";

    fn cfg_file(text: &str) -> (tempfile::TempDir, std::path::PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("config.toml");
        std::fs::write(&p, text).unwrap();
        (d, p)
    }

    #[test]
    fn validate_names_what_strict_does_not_allow_and_set_can_fix_it() {
        let (_d, p) = cfg_file("[[repo]]\nrepo = \"a/b\"\nextra_args = [\"--cpus=2\"]\n");
        let e = run(ConfigCmd::Validate, &p).err().expect("invalid");
        assert_eq!(e.exit, EXIT_BAD_ARGS);
        assert!(
            e.message.contains("repo.a/b.isolation custom"),
            "{}",
            e.message
        );
        set_cmd(&p, "repo.a/b.isolation", "custom", false).unwrap();
        assert!(run(ConfigCmd::Validate, &p).is_ok());
    }

    #[test]
    fn path_reports_location() {
        let (_d, p) = cfg_file(CFG);
        let o = run(ConfigCmd::Path, &p).unwrap();
        assert_eq!(o.value["exists"], true);
        assert_eq!(o.value["path"], p.to_str().unwrap());
        let o = run(ConfigCmd::Path, &p.with_extension("none")).unwrap();
        assert_eq!(o.value["exists"], false);
    }

    #[test]
    fn validate_ok_and_invalid_exit_2() {
        let (_d, p) = cfg_file(CFG);
        let o = run(ConfigCmd::Validate, &p).unwrap();
        assert_eq!(
            (o.value["valid"].clone(), o.value["repos"].clone()),
            (json!(true), json!(1))
        );
        let (_d, bad) = cfg_file("engine = \"lxc\"\n");
        let e = run(ConfigCmd::Validate, &bad).err().unwrap();
        assert_eq!((e.code, e.exit), ("invalid_config", 2));
        let (_d, bad) = cfg_file("engine = [\n");
        assert_eq!(run(ConfigCmd::Validate, &bad).err().unwrap().exit, 2);
        let e = run(ConfigCmd::Validate, &bad.with_extension("none"))
            .err()
            .unwrap();
        assert_eq!((e.code, e.exit), ("no_config", 1));
    }

    #[test]
    fn get_keys() {
        let (_d, p) = cfg_file(CFG);
        let g = |k: Option<&str>| {
            run(
                ConfigCmd::Get {
                    key: k.map(Into::into),
                },
                &p,
            )
        };
        assert_eq!(
            g(Some("engine")).unwrap().value,
            json!({"key": "engine", "value": "auto"})
        );
        assert_eq!(g(Some("backoff.min_secs")).unwrap().value["value"], 2);
        assert_eq!(g(Some("repo.a/b.c.size")).unwrap().value["value"], 2);
        // A default that the file does not spell out.
        assert_eq!(g(Some("repo.a/b.c.enabled")).unwrap().value["value"], true);
        assert!(g(None).unwrap().value["config"]["repo"].is_array());
        assert_eq!(g(Some("nope")).err().unwrap().exit, 3);
        assert_eq!(g(Some("repo.x/y.size")).err().unwrap().exit, 3);
        assert_eq!(g(Some("repo.a/b.c")).err().unwrap().exit, 3);
        assert_eq!(g(Some("repo.nofield")).err().unwrap().exit, 2);
    }

    fn set_cmd(p: &Path, k: &str, v: &str, dry: bool) -> Result<Outcome, CliError> {
        run(
            ConfigCmd::Set {
                key: k.into(),
                value: v.into(),
                dry_run: dry,
            },
            p,
        )
    }

    #[test]
    fn set_writes_and_is_idempotent() {
        let (_d, p) = cfg_file(CFG);
        let o = set_cmd(&p, "backoff.max_secs", "120", false).unwrap();
        assert_eq!(o.value["changed"], true);
        assert_eq!(Config::load(&p).unwrap().backoff.max_secs, 120);
        let o = set_cmd(&p, "repo.a/b.c.size", "5", false).unwrap();
        assert_eq!(o.value["value"], 5);
        assert_eq!(Config::load(&p).unwrap().repos[0].size, 5);
        let o = set_cmd(&p, "engine", "podman", false).unwrap();
        assert_eq!(o.value["value"], "podman");
        let before = std::fs::read_to_string(&p).unwrap();
        let o = set_cmd(&p, "engine", "podman", false).unwrap();
        assert_eq!(o.value["changed"], false);
        assert_eq!(std::fs::read_to_string(&p).unwrap(), before);
    }

    #[test]
    fn set_dry_run_does_not_write() {
        let (_d, p) = cfg_file(CFG);
        let o = set_cmd(&p, "engine", "docker", true).unwrap();
        assert_eq!(
            (o.value["changed"].clone(), o.value["dry_run"].clone()),
            (json!(true), json!(true))
        );
        assert_eq!(std::fs::read_to_string(&p).unwrap(), CFG);
        assert!(o.human.contains("would change"));
    }

    #[test]
    fn set_rejects_invalid_and_leaves_file() {
        let (_d, p) = cfg_file(CFG);
        for (k, v) in [
            ("engine", "lxc"),
            ("repo.a/b.c.size", "0"),
            ("repo.a/b.c.size", "many"),
            ("bogus", "1"),
            ("backoff.min_secs", "0"),
        ] {
            let e = set_cmd(&p, k, v, false).err().unwrap();
            assert_eq!((e.code, e.exit), ("invalid_config", 2), "{k}={v}");
        }
        assert_eq!(std::fs::read_to_string(&p).unwrap(), CFG);
        let e = set_cmd(&p, "repo.x/y.size", "1", false).err().unwrap();
        assert_eq!(e.exit, 3);
    }

    #[test]
    fn set_refuses_legacy_layout() {
        let (_d, p) = cfg_file("[github]\nrepo = \"a/b\"\n");
        let e = set_cmd(&p, "engine", "docker", false).err().unwrap();
        assert_eq!((e.code, e.exit), ("legacy_config", 2));
    }

    #[test]
    fn list_values_parse_as_toml() {
        let (_d, p) = cfg_file(CFG);
        set_cmd(&p, "repo.a/b.c.labels", "[\"x\", \"y\"]", false).unwrap();
        assert_eq!(Config::load(&p).unwrap().repos[0].labels, ["x", "y"]);
    }
}
