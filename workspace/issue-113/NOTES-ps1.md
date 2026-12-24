# #113 follow-up: install.ps1 picks GNU tar (tests-first PR)
After review says "implement": in install.ps1 replace `    tar.exe -xf` with
`    & "$env:SystemRoot\System32\tar.exe" -xf` (tests/install_ps1.rs then passes; measured).
Then update_pr (drop the "Tests only" line), commit_and_push, end with /reviewer.
Do NOT close #113 after merge: the person retests on a real PC once runners are idle (their instruction).
v0.5.0 already contains #138, and install.ps1 is read from main, so no new release is needed to retest.
`runpool update` is unaffected: Rust's Command searches System32 before PATH (from std docs/knowledge, not measured).
