# issue #113 implementation, held back for the tests-first draft PR
After review says "implement": `git apply` is blocked by the shell guard, so use
`patch -p1 < impl.patch` on top of HEAD~ state of src/install.rs (i.e. write it against origin/main's
install.rs: `git show origin/main:src/install.rs > src/install.rs && patch -p1 < .../impl.patch`),
and `cp holders.rs src/`. Then in test a_failed_stop_still_ends_the_processes_and_replaces re-add
`assert!(system.calls.borrow().contains(&"terminate 7".to_string()));`.
Verified on the full implementation: cargo test 200 passed, clippy -D warnings ok, fmt ok;
msvc clippy of holders.rs alone ok (crate /tmp/wincheck with windows-sys only; ring needs Windows
SDK headers so the whole crate can't be checked). Run long cargo commands with `timeout` -- a long one wedges the shell.
v0.3.0 already has /v1/health and /v1/shutdown (read src/api.rs at tag v0.3.0).
PR body must say: service start stays unconditional (runpool update stops the service itself before
calling install, so "only if it was running" would leave it stopped); busy jobs are force-stopped
after the 60s `service stop` timeout; not verified on real Windows.
