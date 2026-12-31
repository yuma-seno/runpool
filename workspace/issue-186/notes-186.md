# #186 step 1 (run of 2026-12-31)
- Linux probe: /tmp/atomaton-workspace/probe.sh (published business-docs designs/186/probe.sh). Network + default/nomap all pass. CI env: memory/pids silently NOT applied (cgroupfs, no user session) -> runpool must read cgroup inside container.
- actions/runner source: job-started hook failure does NOT stop `if: always()` steps (JobExtension.cs ~304, StepsRunner.cs). Fix: hook does `kill -KILL $PPID` (Runner.Worker). JobHookProvider passes no workflow env. Unverified on real GitHub; verify before public repos are enabled.
- Waiting: user runs probe on Windows (podman machine). Then step 2: child issues / engineer.
## Run 2 (user approved; Windows results OK, LAN block unproven)
Children: #192 isolation setting (launched first) -> then #193 network and #194 fork hook in parallel -> #195 limits (after #193) -> #196 README + real-device verification procedure (after all). Then create_pr for atomaton/issue-186; public repos stay discouraged until user verifies on real fork PR + LAN.
- #192,#193,#194 merged; #196 body updated with their handoffs; launching #195, then #196, then create_pr.
