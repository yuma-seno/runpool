def sub(p,o,n,c=1):
    s=open(p).read(); assert o in s,(p,o); open(p,'w').write(s.replace(o,n,c))

# --- review fixes in tests
w='src/settings_model.rs'
sub(w,'''    fn edit_can_empty_labels_and_switch_to_an_image() {''','''    fn edit_can_empty_labels_and_switch_to_an_image() {''')
s=open(w).read(); i=s.index('fn edit_can_empty_labels_and_switch_to_an_image'); j=s.index('..edit_form()',i)
s=s[:j]+'custom: false,\n            nested_containers: false,\n            '+s[j:]
s=s.replace('''    #[test]
    fn edit_can_empty_labels_and_switch_to_an_image() {''','''    #[test]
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
    fn edit_can_empty_labels_and_switch_to_an_image() {''')
open(w,'w').write(s)

# --- config
c='src/config.rs'
sub(c,'#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]\n#[serde(rename_all = "lowercase")]\npub enum Isolation','#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq, clap::ValueEnum)]\n#[serde(rename_all = "lowercase")]\npub enum Isolation')
sub(c,'        pub extra_args: Vec<String>,\n        pub command:','''        pub extra_args: Vec<String>,
        #[serde(default)]
        pub isolation: super::Isolation,
        #[serde(default)]
        pub nested_containers: bool,
        pub command:''')
sub(c,'                extra_args: vec![],\n                command: None,','''                extra_args: vec![],
                isolation: Default::default(),
                nested_containers: false,
                command: None,''')
sub(c,'''                    isolation: Default::default(),
                    nested_containers: false,
                    name_prefix''','''                    isolation: c.container.isolation,
                    nested_containers: c.container.nested_containers,
                    name_prefix''')
sub(c,'# "docker", "podman" or "auto" (docker first, then podman).','# "docker", "podman" or "auto" (rootless Podman first, then Docker, then any Podman).')

# --- engine
e='src/engine.rs'
s=open(e).read()
a=s.index('    /// Resolve `auto` / `docker` / `podman`'); b=s.index('    #[cfg(test)]\n    pub fn fake(')
s=s[:a]+'''    /// Resolve `auto` / `docker` / `podman` to a working binary.
    pub async fn detect(pref: &str) -> Result<Self> {
        Self::detect_with(pref, probe).await
    }

    /// `detect` with the question "is this binary there, and is it rootless" handed in.
    /// `auto` takes a rootless Podman first, the only engine a strict repository accepts,
    /// then Docker, then whatever Podman there is.
    pub async fn detect_with<F, Fut>(pref: &str, probe: F) -> Result<Self>
    where
        F: Fn(&'static str) -> Fut,
        Fut: std::future::Future<Output = Result<Option<bool>, String>>,
    {
        let candidates: &[&'static str] = match pref {
            "docker" => &["docker"],
            "podman" => &["podman"],
            _ => &["podman", "docker"],
        };
        let mut fallback = None;
        let mut failures = Vec::new();
        for &bin in candidates {
            match probe(bin).await {
                Ok(rootless) => {
                    let found = Self {
                        bin: bin.into(),
                        rootless,
                    };
                    if pref == "auto" && bin == "podman" && rootless != Some(true) {
                        fallback = Some(found);
                    } else {
                        return Ok(found);
                    }
                }
                Err(e) => failures.push(e),
            }
        }
        match fallback {
            Some(found) => Ok(found),
            None => bail!(
                "no container engine found (tried: {}): {}",
                candidates.join(", "),
                failures.join("; ")
            ),
        }
    }

'''+s[b:]
s=s.replace('''#[derive(Debug, Clone)]
pub struct Engine {''','''/// Whether `bin` runs at all, and then whether it says it is rootless.
async fn probe(bin: &'static str) -> Result<Option<bool>, String> {
    match tokio_command(bin).arg("--version").status().await {
        Ok(s) if s.success() => Ok(rootless_of(bin).await),
        Ok(s) => Err(format!("`{bin} --version` exited with {s}")),
        Err(e) => Err(format!("`{bin}`: {e}")),
    }
}

async fn rootless_of(bin: &str) -> Option<bool> {
    let format = match bin {
        "podman" => "{{.Host.Security.Rootless}}",
        _ => "{{.SecurityOptions}}",
    };
    let mut cmd = tokio_command(bin);
    cmd.args(["info", "--format", format]).kill_on_drop(true);
    let out = tokio::time::timeout(Duration::from_secs(30), cmd.output())
        .await
        .ok()?
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let said = String::from_utf8_lossy(&out.stdout);
    match bin {
        "podman" => said.trim().parse().ok(),
        _ => Some(said.contains("name=rootless")),
    }
}

#[derive(Debug, Clone)]
pub struct Engine {''')
s=s.replace('use std::process::Stdio;\n','use std::process::Stdio;\nuse std::time::Duration;\n')
open(e,'w').write(s)

# --- isolation
i='src/isolation.rs'
s=open(i).read(); b=s.index('#[cfg(test)]\nmod tests')
head='''//! What a repository's `isolation` allows, and when its runners may be registered.

use crate::config::RepoConfig;
use crate::engine::Engine;
use crate::github::GitHub;
use anyhow::{bail, Context, Result};

/// The rules the file alone can break.
pub fn check_config(engine_pref: &str, repo: &RepoConfig) -> Result<()> {
    let engine = (engine_pref == "docker").then(|| docker_refused(engine_pref));
    refuse(repo, engine)
}

/// Every rule a pool must pass before it starts on `engine`.
pub fn check_engine(repo: &RepoConfig, engine: &Engine) -> Result<()> {
    let problem = match (engine.bin(), engine.rootless()) {
        ("podman", Some(true)) => None,
        ("podman", Some(false)) => Some(
            "the Podman engine is rootful. Make it rootless (on Windows and macOS: \\
             `podman machine set --rootful=false`; on Linux: run runpool as an ordinary user)"
                .to_string(),
        ),
        ("podman", None) => Some(
            "Podman did not answer whether it is rootless. Start it (on Windows and macOS: \\
             `podman machine start`), then reload or restart runpool"
                .to_string(),
        ),
        (bin, _) => Some(docker_refused(bin)),
    };
    refuse(repo, problem)
}

fn docker_refused(bin: &str) -> String {
    format!(
        "the engine is {bin}. Install rootless Podman, then `runpool config set engine podman`"
    )
}

/// One error naming everything `strict` does not allow here, each with its fix.
fn refuse(repo: &RepoConfig, engine_problem: Option<String>) -> Result<()> {
    if !repo.is_strict() {
        return Ok(());
    }
    let id = repo.display_name();
    let mut problems = Vec::new();
    if !repo.extra_args.is_empty() {
        problems.push(format!(
            "extra_args is set. Remove it: `runpool config set repo.{id}.extra_args []` (if it \\
             was there to run containers inside jobs, set `nested_containers = true` instead: \\
             `runpool config set repo.{id}.nested_containers true`)"
        ));
    }
    problems.extend(engine_problem);
    if problems.is_empty() {
        return Ok(());
    }
    bail!(
        "{id}: isolation = \\"strict\\" (the default) does not allow this:\\n- {}\\n\\
         To keep it as it is instead (private repositories only): \\
         `runpool config set repo.{id}.isolation custom`.\\n\\
         `config set` does not edit the old [github] layout: there, write these keys under \\
         [container].",
        problems.join("\\n- ")
    )
}

/// Asked right before each registration. A repository that loosens the walls around its
/// runners is registered only while GitHub confirms that nobody outside can send it jobs.
pub async fn ensure_private(repo: &RepoConfig, engine: &Engine, gh: &GitHub) -> Result<()> {
    let loosened = !repo.extra_args.is_empty()
        || repo.nested_containers
        // An engine that did not say is not known to be rootless.
        || engine.rootless() != Some(true);
    if !loosened {
        return Ok(());
    }
    let id = repo.display_name();
    let why = "a repository using extra_args, a rootful engine or nested_containers must be \\
               private";
    let public = gh.public_repo().await.with_context(|| {
        format!("{id}: not registering a runner: could not confirm it is private ({why})")
    })?;
    match public {
        Some(name) => bail!("{id}: not registering a runner: {name} is public ({why})"),
        None => Ok(()),
    }
}

'''
open(i,'w').write(head+s[b:])

# --- github
g='src/github.rs'
sub(g,'''    pub async fn get_runner(''','''    /// A public repository this scope's runners could take jobs from, if there is one. An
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

    pub async fn get_runner(''')
s=open(g).read()
import re
s=re.sub(r'use anyhow::\{([^}]*)\};', lambda m: 'use anyhow::{bail, '+m.group(1)+'};' if 'bail' not in m.group(1) else m.group(0), s, count=1)
open(g,'w').write(s)

# --- pool
p='src/pool.rs'
sub(p,'''        let jit = self
            .gh''','''        crate::isolation::ensure_private(&self.cfg, &self.engine, &self.gh).await?;

        let jit = self
            .gh''')
sub(p,'''        let mut args = run_extra_args(&self.image, &self.cfg.extra_args);
''','''        let mut args = run_extra_args(&self.image, &self.cfg.extra_args);
        if self.cfg.nested_containers {
            // SELinux separation off and the device for the inner image storage.
            args.extend(
                ["--security-opt", "label=disable", "--device", "/dev/fuse"].map(String::from),
            );
        }
''')

# --- start paths
sub('src/daemon.rs','''        let engine = crate::engine::Engine::detect(&globals.engine).await?;
''','''        let engine = crate::engine::Engine::detect(&globals.engine).await?;
        crate::isolation::check_engine(repo, &engine)?;
''')
sub('src/main.rs','''    let engine = engine::Engine::detect(&cfg.engine).await?;
''','''    let engine = engine::Engine::detect(&cfg.engine).await?;
    isolation::check_engine(&repo, &engine)?;
''')

# --- daemon status
d='src/daemon.rs'
sub(d,'''                    labels: vec![],
                    state: "draining",''','''                    labels: vec![],
                    isolation: Default::default(),
                    nested_containers: false,
                    state: "draining",''')
sub(d,'''        labels: r.labels.clone(),
        state,''','''        labels: r.labels.clone(),
        isolation: r.isolation,
        nested_containers: r.nested_containers,
        state,''')

# --- config validate
sub('src/config_cmd.rs','''            Ok(Outcome::ok(
                json!({"valid": true,''','''            for r in cfg.repos.iter().filter(|r| r.enabled) {
                crate::isolation::check_config(&cfg.engine, r).map_err(|e| {
                    CliError::new("invalid_config", EXIT_BAD_ARGS, format!("{e:#}"))
                })?;
            }
            Ok(Outcome::ok(
                json!({"valid": true,''')

# --- repo CLI
r='src/repo.rs'
s=open(r).read()
a=s.index('pub struct AddArgs'); b=s.index('pub struct SetArgs')
add=s[a:b]
j=add.index('    #[arg(long)]\n    disabled') if '    #[arg(long)]\n    disabled' in add else add.index('    #[arg(long)]\n    dry_run')
add=add[:j]+'''    /// `strict` (the default) or `custom`.
    #[arg(long)]
    isolation: Option<Isolation>,
    /// Jobs run containers inside the runner.
    #[arg(long)]
    nested_containers: bool,
'''+add[j:]
rest=s[b:]
k=rest.index('    #[arg(long)]\n    dry_run')
rest=rest[:k]+'''    /// `strict` or `custom`.
    #[arg(long)]
    isolation: Option<Isolation>,
    /// Jobs run containers inside the runner; `--nested-containers=false` turns it off.
    #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true")]
    nested_containers: Option<bool>,
'''+rest[k:]
s=s[:a]+add+rest
s=s.replace('use crate::config::{self, Config, RepoConfig};','use crate::config::{self, Config, Isolation, RepoConfig};')
s=s.replace('''    if args.disabled {
        v["enabled"] = json!(false);
    }''','''    if args.disabled {
        v["enabled"] = json!(false);
    }
    if let Some(i) = args.isolation {
        v["isolation"] = json!(i);
    }
    if args.nested_containers {
        v["nested_containers"] = json!(true);
    }''')
s=s.replace('''                && args.extra_args.is_empty()
            {''','''                && args.extra_args.is_empty()
                && args.isolation.is_none()
                && args.nested_containers.is_none()
            {''')
s=s.replace('--name-prefix, --label or --extra-arg",','--name-prefix, --label, --extra-arg, --isolation or --nested-containers",')
s=s.replace('''                after.extra_args = args.extra_args;
            }''','''                after.extra_args = args.extra_args;
            }
            if let Some(i) = args.isolation {
                after.isolation = i;
            }
            if let Some(n) = args.nested_containers {
                after.nested_containers = n;
            }''')
s=s.replace('''        "labels": r.labels,
        "state":''','''        "labels": r.labels,
        "isolation": r.isolation,
        "nested_containers": r.nested_containers,
        "state":''')
s=s.replace('''                "{:<32} {:<5} size={} {}",''','''                "{:<32} {:<5} size={} {:<6} {}",''')
s=s.replace('''                r["size"],
                r["state"]''','''                r["size"],
                r["isolation"].as_str().unwrap_or(""),
                r["state"]''')
open(r,'w').write(s)

# --- doctor
m='src/cmds.rs'
sub(m,'''    let bin = match env.engine.detect(pref).await.map(|e| e.bin().to_string()) {
        Ok(bin) => {''','''    let detected = env.engine.detect(pref).await;
    let engine = detected.as_ref().ok().cloned();
    let bin = match detected.map(|e| e.bin().to_string()) {
        Ok(bin) => {''')
sub(m,'"install Docker or Podman, or set `engine` in the config",','"install rootless Podman (Docker needs isolation = \\"custom\\"), or set `engine`",')
sub(m,'''    checks.push(permissions(env));
''','''    for r in &repos {
        let checked = match &engine {
            Some(e) => crate::isolation::check_engine(r, e),
            None => crate::isolation::check_config(pref, r),
        };
        let (ok, detail) = match checked {
            Ok(()) if r.is_strict() => (true, "strict".to_string()),
            Ok(()) => (true, "custom".to_string()),
            Err(e) => (false, format!("{e:#}")),
        };
        let name = format!("isolation:{}", r.display_name());
        checks.push(check(&name, ok, detail, "apply a fix named above"));
    }

    checks.push(permissions(env));
''')

# --- settings window model
sub(w,'''        custom: false,
        nested_containers: false,
        id,''','''        custom: r["isolation"] == "custom",
        nested_containers: r["nested_containers"].as_bool().unwrap_or(false),
        id,''')
sub(w,'''        (false, false) => return Err("give an image or a Dockerfile, not both".into()),
    }
''','''        (false, false) => return Err("give an image or a Dockerfile, not both".into()),
    }
    if f.custom {
        body["isolation"] = json!("custom");
    }
    if f.nested_containers {
        body["nested_containers"] = json!(true);
    }
''')
sub(w,'''    if let Some(o) = config.as_object_mut() {
        o.remove(unset);
    }''','''    if let Some(o) = config.as_object_mut() {
        o.remove(unset);
        // `validate_add` leaves defaults out, so a missing key means "back to the default".
        for key in ["isolation", "nested_containers"] {
            match body.get(key) {
                Some(v) => o.insert(key.into(), v.clone()),
                None => o.remove(key),
            };
        }
    }''')
