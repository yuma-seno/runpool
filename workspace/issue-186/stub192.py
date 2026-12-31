import re
def sub(path, old, new, count=1):
    s = open(path).read()
    assert s.count(old) >= 1, (path, old)
    s = s.replace(old, new, count)
    open(path, "w").write(s)

c = "src/config.rs"
sub(c, "/// One pool: the runners kept alive", '''/// How far a repository's runners are walled off from this machine.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Isolation {
    #[default]
    Strict,
    Custom,
}

/// One pool: the runners kept alive''')
sub(c, "    pub extra_args: Vec<String>,\n    #[serde(default = \"default_prefix\")]", '''    pub extra_args: Vec<String>,
    #[serde(default)]
    pub isolation: Isolation,
    /// Jobs of this repository run containers inside the runner.
    #[serde(default)]
    pub nested_containers: bool,
    #[serde(default = "default_prefix")]''')
sub(c, "                    extra_args: c.container.extra_args,\n", "                    extra_args: c.container.extra_args,\n                    isolation: Default::default(),\n                    nested_containers: false,\n")
sub(c, "    /// Human-readable identity", '''    /// Whether the strict rules apply. Every caller that treats a repository differently by
    /// isolation asks here.
    pub fn is_strict(&self) -> bool {
        self.isolation == Isolation::Strict
    }

    /// Human-readable identity''')
sub(c, "    #[test]\n    fn legacy_minimal_uses_defaults()", '''    #[test]
    fn isolation_is_strict_unless_written_custom() {
        let plain = Config::parse(&one("")).unwrap();
        assert!(plain.repos[0].is_strict());
        assert!(!plain.repos[0].nested_containers);
        let custom =
            Config::parse(&one("isolation=\\"custom\\"\\nnested_containers=true\\n")).unwrap();
        assert!(!custom.repos[0].is_strict());
        assert!(custom.repos[0].nested_containers);
        assert!(Config::parse(&one("isolation=\\"loose\\"\\n")).is_err());
    }

    #[test]
    fn legacy_layout_can_say_custom() {
        let cfg = Config::parse(
            "[github]\\nrepo=\\"a/b\\"\\n[container]\\nisolation=\\"custom\\"\\nnested_containers=true\\n",
        )
        .unwrap();
        assert!(!cfg.repos[0].is_strict());
        assert!(cfg.repos[0].nested_containers);
    }

    #[test]
    fn legacy_minimal_uses_defaults()''')
s = open(c).read()
assert "isolation: Default::default()," in s

# engine
e = "src/engine.rs"
sub(e, "pub struct Engine {\n    bin: String,\n}", '''pub struct Engine {
    bin: String,
    /// What the engine said about itself; `None` when it did not answer.
    rootless: Option<bool>,
}''')
sub(e, "    pub async fn detect(pref: &str) -> Result<Self> {\n", '''    pub async fn detect(pref: &str) -> Result<Self> {
''')
sub(e, "                    return Ok(Self {\n                        bin: (*c).to_string(),\n                    })", "                    return Ok(Self {\n                        bin: (*c).to_string(),\n                        rootless: None,\n                    })")
sub(e, "    pub fn bin(&self) -> &str {", '''    /// `detect` with the question "is this binary there, and is it rootless" handed in.
    pub async fn detect_with<F, Fut>(pref: &str, probe: F) -> Result<Self>
    where
        F: Fn(&'static str) -> Fut,
        Fut: std::future::Future<Output = Result<Option<bool>, String>>,
    {
        let _ = probe;
        bail!("not implemented: {pref}")
    }

    #[cfg(test)]
    pub fn fake(bin: &str, rootless: Option<bool>) -> Self {
        Self {
            bin: bin.into(),
            rootless,
        }
    }

    pub fn rootless(&self) -> Option<bool> {
        self.rootless
    }

    pub fn bin(&self) -> &str {''')
sub(e, "    #[test]\n    fn run_args_never_contain_secret_value()", '''    /// What `detect` picks when each installed binary answers as listed; the rest are absent.
    async fn pick(pref: &str, installed: &[(&str, Option<bool>)]) -> (String, Option<bool>) {
        let e = Engine::detect_with(pref, |bin| {
            let found = installed.iter().find(|(b, _)| *b == bin).map(|(_, r)| *r);
            async move { found.ok_or_else(|| "not found".to_string()) }
        })
        .await
        .unwrap();
        (e.bin().to_string(), e.rootless())
    }

    #[tokio::test]
    async fn auto_takes_rootless_podman_first() {
        let both = [("docker", Some(false)), ("podman", Some(true))];
        assert_eq!(pick("auto", &both).await, ("podman".into(), Some(true)));
    }

    #[tokio::test]
    async fn auto_prefers_docker_to_a_podman_that_is_not_rootless() {
        for podman in [Some(false), None] {
            let both = [("docker", Some(false)), ("podman", podman)];
            assert_eq!(pick("auto", &both).await.0, "docker");
            assert_eq!(pick("auto", &both[1..]).await, ("podman".into(), podman));
        }
    }

    #[tokio::test]
    async fn a_named_engine_is_used_as_is() {
        let both = [("docker", Some(false)), ("podman", Some(true))];
        assert_eq!(pick("docker", &both).await.0, "docker");
        assert_eq!(pick("podman", &both).await.0, "podman");
        assert!(Engine::detect_with("podman", |_| async { Err("not found".to_string()) })
            .await
            .is_err());
    }

    #[test]
    fn run_args_never_contain_secret_value()''')

# isolation module
open("src/isolation.rs", "w").write('''//! What a repository's `isolation` allows, and when its runners may be registered.

use crate::config::RepoConfig;
use crate::engine::Engine;
use crate::github::GitHub;
use anyhow::Result;

/// The rules the file alone can break.
pub fn check_config(engine_pref: &str, repo: &RepoConfig) -> Result<()> {
    let _ = (engine_pref, repo);
    Ok(())
}

/// Every rule a pool must pass before it starts on `engine`.
pub fn check_engine(repo: &RepoConfig, engine: &Engine) -> Result<()> {
    let _ = (repo, engine);
    Ok(())
}

/// Asked right before each registration.
pub async fn ensure_private(repo: &RepoConfig, engine: &Engine, gh: &GitHub) -> Result<()> {
    let _ = (repo, engine, gh);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::github::fake::{FakeGitHub, Visibility};

    fn repo(entry: &str) -> RepoConfig {
        Config::parse(&format!("[[repo]]\\n{entry}"))
            .unwrap()
            .repos
            .remove(0)
    }

    fn rootless() -> Engine {
        Engine::fake("podman", Some(true))
    }

    fn refusal(r: Result<()>) -> String {
        format!("{:#}", r.expect_err("should have been refused"))
    }

    #[test]
    fn strict_refuses_extra_args_and_says_how_to_fix_it() {
        let r = repo("repo=\\"a/b\\"\\nextra_args=[\\"--cpus=2\\"]\\n");
        for msg in [
            refusal(check_config("auto", &r)),
            refusal(check_engine(&r, &rootless())),
        ] {
            assert!(msg.contains("a/b"), "{msg}");
            assert!(msg.contains("repo.a/b.isolation custom"), "{msg}");
            assert!(msg.contains("repo.a/b.extra_args []"), "{msg}");
            assert!(msg.contains("nested_containers = true"), "{msg}");
        }
    }

    #[test]
    fn strict_refuses_every_engine_but_rootless_podman() {
        let r = repo("repo=\\"a/b\\"\\n");
        assert!(check_engine(&r, &rootless()).is_ok());
        for (bin, mode, names) in [
            ("docker", Some(false), "docker"),
            ("docker", Some(true), "docker"),
            ("podman", Some(false), "rootful"),
            ("podman", None, "did not answer"),
        ] {
            let msg = refusal(check_engine(&r, &Engine::fake(bin, mode)));
            assert!(msg.contains(names), "{msg}");
            assert!(msg.contains("engine podman"), "{msg}");
            assert!(msg.contains("repo.a/b.isolation custom"), "{msg}");
        }
    }

    #[test]
    fn a_file_that_names_docker_for_a_strict_repo_is_already_wrong() {
        let msg = refusal(check_config("docker", &repo("repo=\\"a/b\\"\\n")));
        assert!(msg.contains("engine podman"), "{msg}");
    }

    #[test]
    fn every_broken_rule_is_reported_at_once() {
        let r = repo("repo=\\"a/b\\"\\nextra_args=[\\"--cpus=2\\"]\\n");
        let msg = refusal(check_engine(&r, &Engine::fake("docker", Some(false))));
        assert!(msg.contains("extra_args") && msg.contains("engine podman"), "{msg}");
    }

    #[test]
    fn custom_allows_extra_args_and_any_engine() {
        let r = repo("repo=\\"a/b\\"\\nisolation=\\"custom\\"\\nextra_args=[\\"--cpus=2\\"]\\n");
        assert!(check_config("docker", &r).is_ok());
        assert!(check_engine(&r, &Engine::fake("docker", Some(false))).is_ok());
        assert!(check_engine(&r, &Engine::fake("podman", None)).is_ok());
    }

    #[test]
    fn strict_allows_nested_containers() {
        let r = repo("repo=\\"a/b\\"\\nnested_containers=true\\n");
        assert!(check_config("auto", &r).is_ok());
        assert!(check_engine(&r, &rootless()).is_ok());
    }

    /// The three things that make a repository have to be private.
    fn risky(owner: &str) -> [(RepoConfig, Engine); 3] {
        [
            (
                repo(&format!(
                    "{owner}\\nisolation=\\"custom\\"\\nextra_args=[\\"--cpus=2\\"]\\n"
                )),
                rootless(),
            ),
            (
                repo(&format!("{owner}\\nnested_containers=true\\n")),
                rootless(),
            ),
            (
                repo(&format!("{owner}\\nisolation=\\"custom\\"\\n")),
                Engine::fake("docker", Some(false)),
            ),
        ]
    }

    async fn ask(case: &(RepoConfig, Engine), answer: Visibility) -> Result<()> {
        let fake = FakeGitHub::start(answer).await;
        ensure_private(&case.0, &case.1, &fake.client(&case.0)).await
    }

    #[tokio::test]
    async fn a_risky_repo_is_registered_only_when_private() {
        for case in risky("repo=\\"a/b\\"") {
            assert!(ask(&case, Visibility::Private).await.is_ok());
            let msg = refusal(ask(&case, Visibility::Public).await);
            assert!(msg.contains("a/b is public"), "{msg}");
            for unknown in [Visibility::Error, Visibility::Unreadable] {
                let msg = refusal(ask(&case, unknown).await);
                assert!(msg.contains("could not confirm"), "{msg}");
            }
        }
    }

    #[tokio::test]
    async fn a_risky_org_is_registered_only_without_public_repos() {
        for case in risky("org=\\"acme\\"") {
            assert!(ask(&case, Visibility::Private).await.is_ok());
            let msg = refusal(ask(&case, Visibility::Public).await);
            assert!(msg.contains("acme/open is public"), "{msg}");
            for unknown in [Visibility::Error, Visibility::Unreadable] {
                let msg = refusal(ask(&case, unknown).await);
                assert!(msg.contains("could not confirm"), "{msg}");
            }
        }
    }

    #[tokio::test]
    async fn a_repo_using_none_of_them_is_not_looked_up() {
        for case in [
            (repo("repo=\\"a/b\\"\\n"), rootless()),
            (repo("repo=\\"a/b\\"\\nisolation=\\"custom\\"\\n"), rootless()),
        ] {
            let fake = FakeGitHub::start(Visibility::Public).await;
            assert!(ensure_private(&case.0, &case.1, &fake.client(&case.0))
                .await
                .is_ok());
            assert_eq!(fake.requests(), Vec::<String>::new());
        }
    }
}
''')
sub("src/main.rs", "mod install;\n", "mod install;\nmod isolation;\n")

# shared GitHub stand-in
sub("src/github.rs", "#[cfg(test)]\nmod tests {", '''/// A GitHub stand-in: answers the visibility questions, records every request and refuses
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
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let url = format!("http://{}", listener.local_addr().unwrap());
            let seen: Arc<Mutex<Vec<String>>> = Arc::default();
            let log = seen.clone();
            let app = axum::Router::new().fallback(move |method: axum::http::Method, uri: Uri| {
                let log = log.clone();
                async move {
                    log.lock().unwrap().push(format!("{method} {}", uri.path()));
                    let org_list = uri.path().starts_with("/orgs/") && uri.path().ends_with("/repos");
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
mod tests {''')

# pool tests
sub("src/pool.rs", "    #[test]\n    fn backoff_grows_and_caps()", '''    /// One `run_once` of a pool against a GitHub that refuses registration; returns the error
    /// and what GitHub was asked.
    async fn register(entry: &str, answer: Visibility) -> (String, Vec<String>) {
        let cfg = crate::config::Config::parse(&format!("[[repo]]\\nrepo = \\"a/b\\"\\n{entry}"))
            .unwrap()
            .repos
            .remove(0);
        let fake = FakeGitHub::start(answer).await;
        let dir = tempfile::tempdir().unwrap();
        let pool = pool_of(cfg.clone(), fake.client(&cfg), dir.path());
        let (_tx, mut rx) = watch::channel(RUN);
        let err = pool.run_once(0, &mut rx).await.err().expect("refused");
        (format!("{err:#}"), fake.requests())
    }

    fn pool_of(cfg: RepoConfig, gh: GitHub, dir: &std::path::Path) -> Pool {
        Pool {
            backoff: Backoff::default(),
            gh,
            engine: Engine::fake("podman", Some(true)),
            image: cfg.image.clone(),
            state: Arc::new(State::new(dir.join("s.json"), 1, "podman", "img")),
            host: "h".into(),
            cache_dir: Default::default(),
            cache_up: Default::default(),
            cfg,
        }
    }

    const JIT: &str = "POST /repos/a/b/actions/runners/generate-jitconfig";

    #[tokio::test]
    async fn a_public_repo_using_nested_containers_is_never_registered() {
        let (err, asked) = register("nested_containers = true\\n", Visibility::Public).await;
        assert!(err.contains("is public"), "{err}");
        assert_eq!(asked, ["GET /repos/a/b"]);
    }

    #[tokio::test]
    async fn a_private_repo_is_looked_up_right_before_registering() {
        let (_, asked) = register("nested_containers = true\\n", Visibility::Private).await;
        assert_eq!(asked, ["GET /repos/a/b", JIT]);
    }

    #[test]
    fn nested_containers_gives_the_runner_what_inner_containers_need() {
        let parse = |t: &str| {
            crate::config::Config::parse(&format!("[[repo]]\\nrepo = \\"a/b\\"\\nimage = \\"i\\"\\n{t}"))
                .unwrap()
                .repos
                .remove(0)
        };
        let args = |t: &str| {
            let cfg = parse(t);
            let gh = GitHub::new("http://127.0.0.1:1", cfg.scope().unwrap(), "t".into()).unwrap();
            let dir = tempfile::tempdir().unwrap();
            pool_of(cfg, gh, dir.path()).runner_args().0
        };
        assert_eq!(
            args("nested_containers = true\\n"),
            v(&["--security-opt", "label=disable", "--device", "/dev/fuse"])
        );
        assert!(args("").is_empty());
    }

    #[test]
    fn backoff_grows_and_caps()''')
sub("src/pool.rs", "mod tests {\n    use super::*;\n", "mod tests {\n    use super::*;\n    use crate::github::fake::{FakeGitHub, Visibility};\n")

# config_cmd
sub("src/config_cmd.rs", "    #[test]\n    fn path_reports_location()", '''    #[test]
    fn validate_names_what_strict_does_not_allow_and_set_can_fix_it() {
        let (_d, p) =
            cfg_file("[[repo]]\\nrepo = \\"a/b\\"\\nextra_args = [\\"--cpus=2\\"]\\n");
        let e = run(ConfigCmd::Validate, &p).err().expect("invalid");
        assert_eq!(e.exit, EXIT_BAD_ARGS);
        assert!(e.message.contains("repo.a/b.isolation custom"), "{}", e.message);
        set_cmd(&p, "repo.a/b.isolation", "custom", false).unwrap();
        assert!(run(ConfigCmd::Validate, &p).is_ok());
    }

    #[test]
    fn path_reports_location()''')

# repo CLI
sub("src/repo.rs", "    #[tokio::test]\n    async fn add_creates_a_missing_config_file()", '''    #[tokio::test]
    async fn isolation_and_nested_containers_are_set_from_the_command_line() {
        let f = Fixture::file("repo-isolation");
        f.run(&["add", "c/d", "--isolation", "custom", "--nested-containers"])
            .await
            .unwrap();
        let added = f.saved().repos[1].clone();
        assert!(!added.is_strict() && added.nested_containers);
        f.run(&["set", "c/d", "--isolation", "strict", "--nested-containers=false"])
            .await
            .unwrap();
        let changed = f.saved().repos[1].clone();
        assert!(changed.is_strict() && !changed.nested_containers);
    }

    #[tokio::test]
    async fn add_creates_a_missing_config_file()''')

# daemon status reaches the settings window and `repo list`
sub("src/repo.rs", "    #[tokio::test]\n    async fn add_creates_a_missing_config_file()", '''    #[tokio::test]
    async fn list_shows_each_repos_isolation_with_and_without_the_daemon() {
        for f in [
            Fixture::file("repo-list-isolation-file"),
            Fixture::live("repo-list-isolation-live").await,
        ] {
            let out = f.run(&["list"]).await.unwrap();
            assert_eq!(out.value["repos"][0]["isolation"], "strict");
            assert_eq!(out.value["repos"][0]["nested_containers"], false);
        }
    }

    #[tokio::test]
    async fn add_creates_a_missing_config_file()''')

# cmds doctor
m = "src/cmds.rs"
sub(m, "    /// The binary (`docker` / `podman`) that `engine` (auto|docker|podman) resolves to.\n    async fn detect(&self, pref: &str) -> Result<String, String>;", "    /// The engine that `engine` (auto|docker|podman) resolves to.\n    async fn detect(&self, pref: &str) -> Result<crate::engine::Engine, String>;")
sub(m, '''    async fn detect(&self, pref: &str) -> Result<String, String> {
        crate::engine::Engine::detect(pref)
            .await
            .map(|e| e.bin().to_string())
            .map_err''', '''    async fn detect(&self, pref: &str) -> Result<crate::engine::Engine, String> {
        crate::engine::Engine::detect(pref)
            .await
            .map_err''')
sub(m, "    let bin = match env.engine.detect(pref).await {\n        Ok(bin) => {", "    let bin = match env.engine.detect(pref).await.map(|e| e.bin().to_string()) {\n        Ok(bin) => {")
sub(m, "        cache: bool,\n    }\n    impl EngineProbe", "        cache: bool,\n        rootless: Option<bool>,\n    }\n    impl EngineProbe")
sub(m, '''        async fn detect(&self, _: &str) -> Result<String, String> {
            if self.present {
                Ok("docker".into())''', '''        async fn detect(&self, _: &str) -> Result<crate::engine::Engine, String> {
            if self.present {
                Ok(crate::engine::Engine::fake("podman", self.rootless))''')
sub(m, "            cache: true,\n        }\n    }\n", "            cache: true,\n            rootless: Some(true),\n        }\n    }\n")
sub(m, "    #[tokio::test]\n    async fn doctor_surfaces_a_failed_image_build()", '''    #[tokio::test]
    async fn doctor_says_why_a_strict_repo_cannot_run_on_this_engine() {
        let (dir, cfg) = tmp_cfg(CFG);
        let store = MemoryStore::default();
        let engine = FakeEngine {
            rootless: Some(false),
            ..good_engine()
        };
        let o = doctor(&env(&store, dir.path(), cfg, false, engine)).await;
        let c = o.value["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "isolation:a/b")
            .expect("an isolation check");
        assert_eq!(c["ok"], false);
        assert!(c["detail"].as_str().unwrap().contains("rootful"), "{c}");
    }

    #[tokio::test]
    async fn doctor_surfaces_a_failed_image_build()''')

# settings window model
w = "src/settings_model.rs"
sub(w, "    pub public: bool,\n}\n\nimpl RepoRow", '''    pub public: bool,
    /// `isolation = "custom"`.
    pub custom: bool,
    pub nested_containers: bool,
}

impl RepoRow''')
sub(w, '        public: r["public"].as_bool().unwrap_or(false),\n', '        public: r["public"].as_bool().unwrap_or(false),\n        custom: false,\n        nested_containers: false,\n')
sub(w, "    pub dockerfile: String,\n}\n\n/// Validate the form", '''    pub dockerfile: String,
    /// `isolation = "custom"`.
    pub custom: bool,
    pub nested_containers: bool,
}

/// Validate the form''')
s = open(w).read()
i = s.index("    fn edit_form() -> AddForm {")
s = s.replace('            dockerfile: "Dockerfile.ci".into(),\n        }\n    }\n\n    fn shown()', '            dockerfile: "Dockerfile.ci".into(),\n            custom: true,\n            nested_containers: true,\n        }\n    }\n\n    fn shown()')
s = s.replace('''                "dockerfile": "Dockerfile.ci", "future_key": {"k": 1}}))''', '''                "dockerfile": "Dockerfile.ci", "isolation": "custom", "nested_containers": true,
                "future_key": {"k": 1}}))''')
s = s.replace("    fn edit_form() -> AddForm {", '''    #[test]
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

    fn edit_form() -> AddForm {''')
open(w, "w").write(s)
