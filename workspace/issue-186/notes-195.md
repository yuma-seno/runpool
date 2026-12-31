# #195 engineer: tests-only PR opened, then implement
Measured with real podman 5.7.0 here (cgroupfs, no user session): `run --memory 256m --pids-limit 100 --cpus 1` exits 0, inside
memory.max=max, pids.max=17436 (podman default, NOT "max" -> compare <= requested), cpu.max="max 100000".
`podman info` controllers list all of them anyway. `container inspect --size --format {{.SizeRw}}` works (50MiB -> 52440225).
Plan:
- limits.rs: Host from `info --format {{.Host.CPUs}} {{.Host.MemTotal}} {{.Store.GraphRootAllocated}} {{.Store.GraphRootUsed}}` (fail closed);
  probe = `run --rm --userns=nomap --network none --name {runner}-probe --label pool <flags> <helper image> sh -c '<cat memory.max pids.max cpu.max>'`
  before registration; retry without --cpus on error; --memory=Nb --pids-limit=N --cpus=N (stubs' test expects these spellings).
- run_runner: tick watch.every: busy (get_runner) since -> timeout = watch.minute*minutes; inspect --size; kill -> Outcome::Failed(reason).
- Globals gets Arc<AtomicUsize> runners, stored in daemon settle(); main.rs up: repo.size. Add daemon test if cheap.
- config validate zero; TEMPLATE + README (strict only; Windows free space = VM disk not C:).
## Review 1 (tests-only) fixed; on "implement":
- remove every `allow(dead_code)` added for the tests-only state (limits.rs top, config.rs runner_count, pool.rs Pool.runners/watch, Watch).
- reviewer: replace `runners: Default::default()` in daemon.rs/main.rs with the real count (no test catches it -> add one). Update PR body (drop "Tests only" line).
