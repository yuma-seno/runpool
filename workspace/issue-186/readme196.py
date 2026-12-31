import pathlib

p = pathlib.Path("README.md")
s = p.read_text()


def sub(old, new):
    global s
    assert s.count(old) == 1, old
    s = s.replace(old, new)


sub(
    "- **Docker or Podman**, Linux / macOS / Windows hosts (Linux containers).\n",
    "- **Rootless Podman** by default, Linux / macOS / Windows hosts (Linux containers). Docker works for repositories set to [`isolation = \"custom\"`](#isolation).\n",
)

sub(
    "1. Install with the one-liner above.\n",
    "1. Install with the one-liner above, and install rootless [Podman](https://podman.io) (Windows / macOS: `podman machine init`, then `podman machine start`).\n",
)

sub(
    """- Do not register public repositories: anyone can open a pull request that runs code in your container.
""",
    """- Do not register public repositories (see [Public repositories](#public-repositories)).
- A `strict` runner needs `jq` in the image: without it the [fork hook](#fork-jobs-are-stopped) stops **every** job. The default image and `examples/Dockerfile` have it.
""",
)

sub(
    "## Network of a strict runner\n",
    """## Isolation

Each `[[repo]]` has `isolation = "strict"` (the default) or `"custom"`.

| | `strict` | `custom` |
|---|---|---|
| Engine | rootless Podman only | Docker or Podman, rootful too |
| `extra_args` | refused | allowed |
| [Network wall](#network-of-a-strict-runner) | yes | no |
| [Resource limits](#limits-of-a-strict-runner) | yes | no |
| [Fork jobs stopped](#fork-jobs-are-stopped) | yes | no |
| Container runs without your user's id (`--userns=nomap`) | yes | no |

```sh
runpool config set repo.OWNER/REPO.isolation custom   # then restart runpool
```

Use `custom` only for private repositories whose code you trust, for example when jobs must reach your LAN.

`nested_containers = true` lets jobs run [containers inside the runner](#containers-inside-jobs). It is allowed under `strict`, but loosens the runner, so the repository has to be private. The same holds for `extra_args` and for an engine not confirmed rootless: before each registration runpool asks GitHub, and registers nothing if the repository is public or the answer does not come. For an `org` entry one public repository in the organisation is enough. **This is the only case in which runpool refuses a public repository**; `custom` with a rootless engine and neither setting is not checked.

`runpool doctor` reports each repository as `isolation:OWNER/REPO`.

### After updating from a version without `isolation`

Every repository becomes `strict`. **These setups stop starting until you change them**; the error names the repository and the fix.

| Setup | What to do |
|---|---|
| Docker, rootful Podman, or a Podman that does not answer | [Move to rootless Podman](#move-from-docker-to-podman-without-stopping-jobs), or set `isolation = "custom"` |
| `extra_args` | Empty it (use `nested_containers = true` if it was for containers inside jobs), or set `custom` |
| The memory or process limit does not take effect | Run under a user that is given those cgroup controllers, or set `custom` |
| Less than 10 GiB free for the engine | Free space, or lower `min_free_disk_gb` |

In the old `[github]` layout, put these keys under `[container]`.

These start, but jobs may fail or behave differently:

- A custom image without `jq`: every job is stopped.
- Jobs that need the LAN, the host, IPv6 or a port other than 80 and 443 (`git` over SSH).
- Jobs for [events that are not let through](#fork-jobs-are-stopped), such as `check_run` or `status`.
- An image's own `ACTIONS_RUNNER_HOOK_JOB_STARTED` is replaced.
- A Dockerfile copied from an older `examples/Dockerfile`: copy it again. Its `/etc/subuid` and `/etc/subgid` ranges must stay within ids 0-65535.
- The cache starts empty (see below).

## Network of a strict runner
""",
)

sub(
    "Private, carrier-grade NAT and link-local ranges, IPv6, and the host's own addresses (a public one too) are refused. So `git` or `ssh` over port 22 does not work: use HTTPS.\n",
    """Private, carrier-grade NAT and link-local ranges, IPv6, and the host's own addresses (a public one too) are refused. So `git` or `ssh` over port 22 does not work: use HTTPS.

"The host's own addresses" are those on its network interfaces (and, under `podman machine`, the one your computer sends from), read when a runner starts. A public address that is **not** on an interface is not refused: a cloud machine behind 1:1 NAT, or your router's public address, which may forward back into your LAN. The same goes for a LAN numbered with public addresses.
""",
)

sub(
    "## Containers inside jobs\n",
    """## Fork jobs are stopped

A `strict` runner has a job-started hook that runs before the job's steps, `container:` and `services:`. For a job it does not let through, it prints `runpool: stopping this job: <reason>` and kills the runner's worker process, so that not even `if: always()` or `post` steps run.

| Event | Let through |
|---|---|
| `pull_request`, `pull_request_target`, `pull_request_review`, `pull_request_review_comment`, `workflow_run` | only when the head repository is this repository |
| `push`, `create`, `delete`, `release`, `deployment`, `deployment_status`, `merge_group`, `schedule`, `workflow_dispatch`, `repository_dispatch` | yes |
| `issues`, `issue_comment`, `discussion`, `discussion_comment` | yes (the default branch's workflow runs) |
| anything else | no |

It also stops the job when it cannot judge it: no `jq`, or a missing or unreadable event.

**The hook cannot tell** that a workflow started by `workflow_dispatch`, `issue_comment` or another event let through then fetches a fork's code in one of its own steps (`gh pr checkout`, `actions/checkout` with `ref: refs/pull/N/head`, ...). Do not write such a workflow for these runners, or check the head repository in it yourself.

## What is not walled off

| Left open | What can happen |
|---|---|
| The kernel is shared | A job that exploits a kernel or engine flaw gets out of every wall above and may reach other jobs, the token and your files. Keep the host and `podman machine` updated |
| Windows `C:` | Under WSL your drives are mounted in the VM (`/mnt/c`): a job that gets out of its container may read and write them. `--userns=nomap` does not prevent it |
| CPU limit | Where rootless Podman is not given the CPU controller it does not apply; runpool warns and goes on |
| Disk | Checked once a minute, volumes not counted: a fast writer can fill the disk in between |
| Ports 80 and 443 | A job can send anything out, mine within its limits and use your bandwidth |
| Secrets given to the job | The job can read and send them (`GITHUB_TOKEN`, API keys). The same is true on GitHub-hosted runners |

## Public repositories

**Do not register a public repository until you have run the checks below on your own machine and all of them pass.** Parts of these walls have only been tested against a simulated runner and engine. Passing does not remove what is [not walled off](#what-is-not-walled-off): outsiders can try as often as they like, and then only the kernel is left.

### Checks before enabling a public repository

Use a **new public repository made for this test**, with no secrets, registered with the default `strict` settings and `labels = ["self-hosted", "runpool", "runpool-check"]` (no other runner may have `runpool-check`). Remove its entry and delete the repository afterwards. Keep the output of `runpool up` (or `runpool.log`) open.

#### 1. A fork pull request is stopped

Commit this to the default branch as `.github/workflows/fork-check.yml`:

```yaml
name: runpool fork check
on: pull_request
jobs:
  steps:
    runs-on: [self-hosted, runpool-check]
    timeout-minutes: 10
    steps:
      - run: echo RUNPOOL-CHECK-MAIN
      - if: always()
        uses: actions/checkout@v4      # would add a "Post" step
      - if: always()
        run: |
          echo RUNPOOL-CHECK-ALWAYS
          sleep 300
  container:
    runs-on: [self-hosted, runpool-check]
    timeout-minutes: 10
    container: alpine:3
    steps:
      - run: echo RUNPOOL-CHECK-CONTAINER
  services:
    runs-on: [self-hosted, runpool-check]
    timeout-minutes: 10
    services:
      redis:
        image: redis:7-alpine
    steps:
      - run: echo RUNPOOL-CHECK-SERVICES
```

First, as a control, open a pull request from a **branch of the same repository**. The `steps` job must print `RUNPOOL-CHECK-MAIN` and `RUNPOOL-CHECK-ALWAYS`. (With the default image the other two fail at `Initialize containers`; that is expected.)

Then fork the repository to another account or organisation, open a pull request from the fork, and approve the run if GitHub asks. **Pass** only if all of these hold for all three jobs:

- The job does not succeed.
- Its log on GitHub shows `runpool: stopping this job: the head repository is ...`.
- The log has no `RUNPOOL-CHECK-` line, no `Initialize containers` step and no `Post Run actions/checkout` step.
- In runpool's output, the runner that took the `steps` job ends and is replaced in under 5 minutes. A longer life means the `sleep` ran.

If the reason is missing from the log, or GitHub shows the job as running for a long time, that is a fail: report it.

#### 2. The LAN and the host's public address are refused

Commit this as `.github/workflows/wall-check.yml`:

```yaml
name: runpool wall check
on:
  workflow_dispatch:
    inputs:
      targets:
        description: URLs that must NOT answer, separated by spaces
        required: true
jobs:
  wall:
    runs-on: [self-hosted, runpool-check]
    steps:
      - name: The internet is reachable
        run: curl -sS -o /dev/null --max-time 20 https://api.github.com
      - name: The limits are set
        run: |
          cd /sys/fs/cgroup
          head memory.max pids.max cpu.max
          [ "$(cat memory.max)" != max ] && [ "$(cat pids.max)" != max ]
      - name: The targets do not answer
        env:
          TARGETS: ${{ inputs.targets }}
        run: |
          failed=0
          for url in $TARGETS; do
            if curl -ksS -o /dev/null --noproxy '*' --max-time 10 "$url"; then
              echo "FAIL: reached $url"; failed=1
            else
              echo "ok: no answer from $url"
            fi
          done
          exit $failed
```

A target only proves something if it listens on port **80 or 443** (other ports are refused whatever the address) and **answers from outside the runner**. So run `curl -k <url>` for each one first and see a response.

- **LAN** (a machine directly on a home or office network): your router's admin page, such as `http://192.168.1.1/`, and a second machine on the LAN serving a page (`sudo python3 -m http.server 80 --directory "$(mktemp -d)"`).
- **Host's public address** (a VPS or other machine whose global IPv4 is listed by `ip -4 addr`, or by `ipconfig` / `ifconfig`): serve a page on that machine with the command above, open port 80, check `http://<its public IP>/` from another computer, and use that URL. Stop the server afterwards.
- **Your router's public address**, if it forwards port 80 or 443 into your LAN. Expect this one to fail (see [Network](#network-of-a-strict-runner)): then do not forward those ports while a public repository is registered.

**Pass**: the run is green. Every target printed `ok`, and `memory.max` and `pids.max` are numbers. A `cpu.max` starting with `max` means there is no CPU limit on this machine.

#### 3. runpool works end to end

On every kind of machine you will use (Linux; Windows and macOS with `podman machine`):

1. Install, `runpool repo add`, `runpool token set`, then `runpool up` or `runpool service start`.
2. `runpool doctor` shows `isolation:OWNER/REPO` as `strict` and passing.
3. The repository's **Settings → Actions → Runners** lists the runners as idle.
4. Run the wall check above. It is green, and afterwards a new runner is idle in the list.
5. `runpool stop` (or `runpool service stop`): the runners disappear from the list and `podman ps -a` shows no runner or `-net` container.

**Pass**: every step behaves as written. A `limit does not take effect` error in `runpool status` means runpool refuses to run on that machine, as it should; do not use it for `strict` repositories.

## Containers inside jobs
""",
)

sub(
    "- Public repositories: self-hosted runners on public repos run untrusted PR code; prefer private repos.\n",
    "- Public repositories: self-hosted runners on public repos run untrusted code. See [Public repositories](#public-repositories) before registering one.\n",
)

p.write_text(s)
