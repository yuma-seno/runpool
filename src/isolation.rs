//! What a repository's `isolation` allows, and when its runners may be registered.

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
            "the Podman engine is rootful. Use a rootless one (`runpool config set engine \
             podman`, and make Podman rootless: on Windows and macOS `podman machine set \
             --rootful=false`; on Linux run runpool as an ordinary user)"
                .to_string(),
        ),
        ("podman", None) => Some(
            "Podman did not answer whether it is rootless. Start it (on Windows and macOS: \
             `podman machine start`; `runpool config set engine podman` if it is not the \
             configured engine), then restart runpool"
                .to_string(),
        ),
        (bin, _) => Some(docker_refused(bin)),
    };
    refuse(repo, problem)
}

fn docker_refused(bin: &str) -> String {
    format!("the engine is {bin}. Install rootless Podman, then `runpool config set engine podman`")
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
            "extra_args is set. Remove it: `runpool config set repo.{id}.extra_args []` (if it \
             was there to run containers inside jobs, set `nested_containers = true` instead: \
             `runpool config set repo.{id}.nested_containers true`)"
        ));
    }
    problems.extend(engine_problem);
    if problems.is_empty() {
        return Ok(());
    }
    bail!(
        "{id}: isolation = \"strict\" (the default) does not allow this:\n- {}\n\
         To keep it as it is instead (private repositories only): \
         `runpool config set repo.{id}.isolation custom`.\n\
         Restart runpool after changing the file. `config set` does not edit the old [github] \
         layout: there, write these keys under [container].",
        problems.join("\n- ")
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
    let why = "a repository using extra_args, a rootful engine or nested_containers must be \
               private";
    let public = gh.public_repo().await.with_context(|| {
        format!("{id}: not registering a runner: could not confirm it is private ({why})")
    })?;
    match public {
        Some(name) => bail!("{id}: not registering a runner: {name} is public ({why})"),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::github::fake::{FakeGitHub, Visibility};

    fn repo(entry: &str) -> RepoConfig {
        Config::parse(&format!("[[repo]]\n{entry}"))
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
        let r = repo("repo=\"a/b\"\nextra_args=[\"--cpus=2\"]\n");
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
        let r = repo("repo=\"a/b\"\n");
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
        let msg = refusal(check_config("docker", &repo("repo=\"a/b\"\n")));
        assert!(msg.contains("engine podman"), "{msg}");
    }

    #[test]
    fn every_broken_rule_is_reported_at_once() {
        let r = repo("repo=\"a/b\"\nextra_args=[\"--cpus=2\"]\n");
        let msg = refusal(check_engine(&r, &Engine::fake("docker", Some(false))));
        assert!(
            msg.contains("extra_args") && msg.contains("engine podman"),
            "{msg}"
        );
    }

    #[test]
    fn custom_allows_extra_args_and_any_engine() {
        let r = repo("repo=\"a/b\"\nisolation=\"custom\"\nextra_args=[\"--cpus=2\"]\n");
        assert!(check_config("docker", &r).is_ok());
        assert!(check_engine(&r, &Engine::fake("docker", Some(false))).is_ok());
        assert!(check_engine(&r, &Engine::fake("podman", None)).is_ok());
    }

    #[test]
    fn strict_allows_nested_containers() {
        let r = repo("repo=\"a/b\"\nnested_containers=true\n");
        assert!(check_config("auto", &r).is_ok());
        assert!(check_engine(&r, &rootless()).is_ok());
    }

    /// The three things that make a repository have to be private.
    fn risky(owner: &str) -> [(RepoConfig, Engine); 3] {
        [
            (
                repo(&format!(
                    "{owner}\nisolation=\"custom\"\nextra_args=[\"--cpus=2\"]\n"
                )),
                rootless(),
            ),
            (
                repo(&format!("{owner}\nnested_containers=true\n")),
                rootless(),
            ),
            (
                repo(&format!("{owner}\nisolation=\"custom\"\n")),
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
        for case in risky("repo=\"a/b\"") {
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
        for case in risky("org=\"acme\"") {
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
            (repo("repo=\"a/b\"\n"), rootless()),
            (repo("repo=\"a/b\"\nisolation=\"custom\"\n"), rootless()),
        ] {
            let fake = FakeGitHub::start(Visibility::Public).await;
            assert!(ensure_private(&case.0, &case.1, &fake.client(&case.0))
                .await
                .is_ok());
            assert_eq!(fake.requests(), Vec::<String>::new());
        }
    }
}
