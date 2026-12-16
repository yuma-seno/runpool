# runpool

A small, resident manager that keeps **N ephemeral GitHub Actions self-hosted runners** alive in Docker or Podman containers.
Every runner takes exactly one job, then its container is thrown away (`--rm`) and a fresh one starts — a clean machine for every job.

- **No PAT in containers.** The host calls the [JIT config API](https://docs.github.com/en/rest/actions/self-hosted-runners#create-configuration-for-a-just-in-time-runner-for-a-repository) (`generate-jitconfig`); the container only receives a single-use JIT config, passed as an environment variable (never on the command line).
- **Docker or Podman**, Linux / macOS / Windows hosts (Linux containers).
- **Keeps the pool full:** crashes and API errors restart with exponential backoff + jitter (honours `Retry-After`).
- **Clean shutdown:** Ctrl+C / SIGTERM stops idle runners, lets busy ones finish; a second Ctrl+C forces. Leftover registrations/containers from a crashed run are cleaned on start.
- **Bring your own image**, or point at a Dockerfile and runpool builds it before starting.

## Quick start

```sh
cargo install --git https://github.com/yuma-seno/runpool   # or build from source
runpool init                       # writes runpool.toml
$EDITOR runpool.toml               # set github.repo (or org)
export GITHUB_TOKEN=github_pat_... # Fine-grained PAT, see below
runpool up                         # keep 4 runners alive
runpool status                     # from another terminal
```

In your workflow: `runs-on: [self-hosted, runpool]` (any label set in `[pool].labels`).

### Token

Fine-grained PAT, kept on the host only:

| Target | Permission |
|---|---|
| repository | Repository permissions → **Administration: Read and write** |
| organization | Organization permissions → **Self-hosted runners: Read and write** |

## Images

Default: `myoung34/github-runner:ubuntu-noble` (runner + a minimal toolset).

```toml
[container]
image = "ghcr.io/me/my-runner:1"        # any image that starts a runner from $ACTIONS_RUNNER_INPUT_JITCONFIG
# or
dockerfile = "examples/Dockerfile"       # built on `up`, used instead of `image`
build_context = "examples"               # optional
```

or `runpool up --dockerfile path/to/Dockerfile`. The tag is derived from the Dockerfile's content, so edits rebuild and unchanged files hit the layer cache.
`examples/Dockerfile` is a thin layer on top of the default image. For an image closer to GitHub-hosted `ubuntu-latest`, base your Dockerfile on `catthehacker/ubuntu:full-*` (very large, ~20 GB) plus the [actions/runner](https://github.com/actions/runner) release tarball.

The JIT config is exposed to the container as `$ACTIONS_RUNNER_INPUT_JITCONFIG` (change with `jit_env`). If your image needs a different entry command, set `command = [...]`.

## Commands

| Command | |
|---|---|
| `runpool init [--force]` | write a template `runpool.toml` |
| `runpool up` (alias `run`) | run the pool in the foreground; flags: `--dockerfile`, `--build-context`, `--image`, `--size`, `--engine` |
| `runpool status [--json]` | slots, phases, job counts, last errors (read from `runpool.state.json`) |

`-c/--config` selects another config file. `RUST_LOG=debug` for more logs. Run under systemd / launchd / Task Scheduler for always-on use.

## Notes & limits

- One runpool instance per host and `name_prefix` (startup cleanup removes offline registrations with that prefix).
- Mounting `/var/run/docker.sock` through `extra_args` gives jobs control of the host's Docker — only do that for trusted repositories.
- Public repositories: self-hosted runners on public repos run untrusted PR code; prefer private repos.

## Development

```sh
cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check
```

MIT licensed.
