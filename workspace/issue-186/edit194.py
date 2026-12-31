def sub(p, a, b):
    s=open(p).read(); assert s.count(a)==1,(p,a,s.count(a)); open(p,'w').write(s.replace(a,b))
p='src/pool.rs'
sub(p,'''        let c = &self.cfg;
        let (run_args, command) = self.runner_args();
        let cached = self.cache_up.load(Ordering::Relaxed);
        let mut child = match self.engine.spawn_runner(
            &name,
            &c.display_name(),
            &self.image,
            &c.jit_env,
            &jit.encoded_jit_config,
            &run_args,
            command.as_deref(),
        ) {''','''        let cached = self.cache_up.load(Ordering::Relaxed);
        let mut child = match self.spawn(&name, &jit.encoded_jit_config).await {''')
sub(p,'''    fn runner_name(&self, slot: usize) -> String {''','''    /// Start the container of one registered runner; its output is the child's.
    async fn spawn(&self, name: &str, jit: &str) -> Result<tokio::process::Child> {
        let (run_args, command) = self.runner_args();
        self.engine.spawn_runner(
            name,
            &self.cfg.display_name(),
            &self.image,
            &self.cfg.jit_env,
            jit,
            &run_args,
            command.as_deref(),
        )
    }

    fn runner_name(&self, slot: usize) -> String {''')
sub(p,'''        assert_eq!(
            args("nested_containers = true\\n"),
            v(&["--security-opt", "label=disable", "--device", "/dev/fuse"])
        );
        assert!(args("").is_empty());
''','''        let hook = "ACTIONS_RUNNER_HOOK_JOB_STARTED=/runpool-job-started.sh";
        assert_eq!(
            args("nested_containers = true\\n"),
            v(&[
                "--security-opt",
                "label=disable",
                "--device",
                "/dev/fuse",
                "-e",
                hook
            ])
        );
        assert_eq!(args(""), v(&["-e", hook]));
''')
sub(p,'''    #[test]
    fn backoff_grows_and_caps() {''','''    /// What a pool asked of the engine to start one runner.
    #[cfg(target_os = "linux")]
    struct Started {
        dir: tempfile::TempDir,
        result: Result<()>,
    }

    #[cfg(target_os = "linux")]
    impl Started {
        const HOOK: &'static str = "ACTIONS_RUNNER_HOOK_JOB_STARTED=/runpool-job-started.sh";

        async fn new(entry: &str, cache_up: bool, copy_fails: bool) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let engine = dir.path().join("podman");
            let script = concat!(env!("CARGO_MANIFEST_DIR"), "/src/testdata/fake-engine.sh");
            std::os::unix::fs::symlink(script, &engine).unwrap();
            if copy_fails {
                std::fs::write(dir.path().join("fail-cp"), "").unwrap();
            }
            let cfg = crate::config::Config::parse(&format!(
                "[[repo]]\\nrepo = \\"a/b\\"\\nimage = \\"i\\"\\ncommand = [\\"./go\\"]\\n{entry}"
            ))
            .unwrap()
            .repos
            .remove(0);
            let gh = GitHub::new("http://127.0.0.1:1", cfg.scope().unwrap(), "t".into()).unwrap();
            let mut pool = pool_of(cfg, gh, dir.path());
            pool.engine = Engine::fake(engine.to_str().unwrap(), Some(true));
            pool.cache_up.store(cache_up, Ordering::SeqCst);
            let result = match pool.spawn("r1", "secret-jit").await {
                Ok(mut child) => {
                    child.wait().await.unwrap();
                    Ok(())
                }
                Err(e) => Err(e),
            };
            Self { dir, result }
        }

        fn read(&self, name: &str) -> String {
            std::fs::read_to_string(self.dir.path().join(name)).unwrap_or_default()
        }

        fn calls(&self) -> Vec<String> {
            self.read("calls").lines().map(String::from).collect()
        }

        /// The arguments the container was made with.
        fn container(&self) -> Vec<String> {
            let made = if self.calls().iter().any(|c| c == "create") {
                "create.args"
            } else {
                "run.args"
            };
            self.read(made).lines().map(String::from).collect()
        }

        /// Run the hook that was copied into the container against a pull request from `head`.
        fn job_from(&self, head: &str) -> Vec<crate::hook::harness::Run> {
            let event = self.dir.path().join("event.json");
            let payload = format!(r#"{{"pull_request":{{"head":{{"repo":{{"full_name":"{head}"}}}}}}}}"#);
            std::fs::write(&event, payload).unwrap();
            let env = [
                ("GITHUB_EVENT_NAME", "pull_request"),
                ("GITHUB_EVENT_PATH", event.to_str().unwrap()),
                ("GITHUB_REPOSITORY", "a/b"),
            ];
            crate::hook::harness::SHELLS
                .iter()
                .map(|s| crate::hook::harness::run(s, &self.dir.path().join("copied"), &env))
                .collect()
        }
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_strict_runner_starts_with_the_hook_that_stops_forks() {
        use std::os::unix::fs::PermissionsExt;
        let s = Started::new("", false, false).await;
        s.result.as_ref().unwrap();
        assert_eq!(s.calls(), ["create", "cp", "start"], "copied before it starts");
        assert!(s.container().iter().any(|a| a == Started::HOOK));
        assert_eq!(s.read("copied-to"), "/runpool-job-started.sh\\n");
        // The runner is not the file's owner, so others must be able to read it.
        let mode = std::fs::metadata(s.dir.path().join("copied"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o004, 0o004, "{mode:o}");
        assert!(s.job_from("outsider/b").iter().all(|r| r.worker_killed));
        assert!(s.job_from("a/b").iter().all(|r| r.passed));
        // The image starts the way it always did, and the secret stays out of the arguments.
        let made = s.container();
        assert!(!made.iter().any(|a| a == "--entrypoint"), "{made:?}");
        assert_eq!(made[made.len() - 2..], ["i", "./go"]);
        assert!(!made.iter().any(|a| a.contains("secret-jit")));
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_strict_runner_without_the_hook_is_never_started() {
        let s = Started::new("", false, true).await;
        assert!(s.result.is_err());
        assert_eq!(s.calls(), ["create", "cp", "rm"]);
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_custom_runner_gets_no_guard() {
        let s = Started::new("isolation = \\"custom\\"\\n", false, false).await;
        s.result.as_ref().unwrap();
        assert_eq!(s.calls(), ["run"]);
        assert!(!s.container().iter().any(|a| a == Started::HOOK));
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_custom_runner_with_a_cache_gets_the_warning_hook_only() {
        let entry = "isolation = \\"custom\\"\\n[repo.cache]\\nimage = \\"srv\\"\\n";
        let s = Started::new(entry, true, false).await;
        s.result.as_ref().unwrap();
        assert_eq!(s.calls(), ["create", "cp", "start"]);
        // The start script points the runner at it only when the cache is out of reach.
        assert!(!s.container().iter().any(|a| a == Started::HOOK));
        assert!(s.job_from("outsider/b").iter().all(|r| r.passed));
    }

    #[test]
    fn backoff_grows_and_caps() {''')

p='src/cache.rs'
sub(p,'fn zero_replacements_report_zero_and_leave_a_job_warning_hook()','fn zero_replacements_report_zero_and_turn_the_job_warning_on()')
sub(p,'''        assert_eq!(hook_line, format!("hook={}", hook.display()));
        assert!(body.contains("::warning::"), "{body}");''','''        // The third argument marks the cache as out of reach; the installed hook reads it.
        assert_eq!(hook_line, format!("hook={}", crate::hook::PATH));
        assert!(hook.exists(), "{body}");''')
