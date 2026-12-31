def sub(p, a, b):
    s=open(p).read(); assert s.count(a)==1,(p,a,s.count(a)); open(p,'w').write(s.replace(a,b))
p='src/hook.rs'
sub(p,'pub const PATH: &str =','// Unused until the hook is implemented.\n#[allow(dead_code)]\npub const PATH: &str =')
sub(p,'pub fn script(','#[allow(dead_code)]\npub fn script(')

p='src/testdata/fake-engine.sh'
sub(p,'''printf '%s\\n' "$@" >"$d/$1.args"
''','''printf '%s\\n' "$@" >"$d/$1.args"
# A container gets the variables of the call that makes it, so only that call's value counts.
if [ "$1" = run ] || [ "$1" = create ]; then
  printf '%s' "$ACTIONS_RUNNER_INPUT_JITCONFIG" >"$d/jitconfig"
fi
''')

p='src/pool.rs'
sub(p,'''        assert!(!made.iter().any(|a| a.contains("secret-jit")));
    }
''','''        assert!(!made.iter().any(|a| a.contains("secret-jit")));
        s.assert_jit_reached_the_container();
    }

    /// The cache changes how the runner starts, which must not cost it the guard.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_strict_runner_with_a_cache_still_stops_forks() {
        let s = Started::new("[repo.cache]\\nimage = \\"srv\\"\\n", true, false).await;
        s.result.as_ref().unwrap();
        assert_eq!(s.calls(), ["create", "cp", "start"]);
        assert!(s.container().iter().any(|a| a == Started::HOOK));
        assert!(s.job_from("outsider/b").iter().all(|r| r.worker_killed));
        assert!(s.job_from("a/b").iter().all(|r| r.passed));
        s.assert_jit_reached_the_container();
    }
''')
sub(p,'''        /// Run the hook that was copied''','''        /// The arguments only name the variable, so the value has to come with that call.
        fn assert_jit_reached_the_container(&self) {
            let made = self.container();
            assert!(
                made.windows(2)
                    .any(|w| w == ["-e", "ACTIONS_RUNNER_INPUT_JITCONFIG"]),
                "{made:?}"
            );
            assert_eq!(self.read("jitconfig"), "secret-jit");
        }

        /// Run the hook that was copied''')
sub(p,'''        s.result.as_ref().unwrap();
        assert_eq!(s.calls(), ["run"]);''','''        s.result.as_ref().unwrap();
        assert_eq!(s.calls(), ["run"]);
        s.assert_jit_reached_the_container();''')
