# runpool

Repository name: `runpool` (Atomaton operation check).

A small, resident manager that keeps **N ephemeral GitHub Actions self-hosted runners** alive in Docker or Podman containers.
Every runner takes exactly one job, then its container is thrown away (`--rm`) and a fresh one starts — a clean machine for every job.

- **No PAT in containers.** The host calls the [JIT config API](https://docs.github.com/en/rest/actions/self-hosted-runners#create-configuration-for-a-just-in-time-runner-for-a-repository) (`generate-jitconfig`); the container only receives a single-use JIT config, passed as an environment variable (never on the command line).
- **Docker or Podman**, Linux / macOS / Windows hosts (Linux containers).
- **Keeps the pool full:** crashes and API errors restart with exponential backoff + jitter (honours `Retry-After`).
- **Clean shutdown:** Ctrl+C / SIGTERM stops idle runners, lets busy ones finish; a second Ctrl+C forces. `runpool stop` does the same for a resident process started by hand, and `runpool service stop` drains it before falling back to the OS stop; both report `"shutdown": "drained"` or `"forced"` in `--json`. Leftover registrations/containers from a crashed run are cleaned on start.
- **Bring your own image**, or point at a Dockerfile and runpool builds it before starting.

## Install

One line, no Rust toolchain needed. The installer downloads the archive for your platform from [Releases](https://github.com/yuma-seno/runpool/releases), verifies it against `SHA256SUMS`, and runs `runpool install`. Running it over an existing install upgrades it: the resident process is stopped first (and on Windows any other process running the installed executable is ended), then started again.

```powershell
# Windows
irm https://raw.githubusercontent.com/yuma-seno/runpool/main/install.ps1 | iex
```

```sh
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/yuma-seno/runpool/main/install.sh | sh
```

The installers read these environment variables (`install.sh` and `install.ps1` read the same two; the source is `install.sh:7` and `install.ps1:10-11`):

| Variable | Meaning | Default |
|---|---|---|
| `RUNPOOL_VERSION` | Release tag to install, such as `vX.Y.Z`. | unset: the latest release (`.../releases/latest/download`) |
| `RUNPOOL_RELEASE_URL` | Directory or URL holding the archive and `SHA256SUMS`, replacing GitHub Releases. Takes precedence over `RUNPOOL_VERSION`. A local absolute path works in `install.sh`, which turns it into `file://`. (`runpool update` reads a different thing from this variable: the release JSON, `src/update.rs:15`.) | unset: GitHub Releases, using `RUNPOOL_VERSION` if set, otherwise the latest release |

### Manual download

Download the archive for your platform from Releases:

| Platform | Asset |
|---|---|
| Windows x64 | `runpool-vX.Y.Z-x86_64-pc-windows-msvc.zip` |
| Linux x64 (static) | `runpool-vX.Y.Z-x86_64-unknown-linux-musl.tar.gz` |
| Linux arm64 (static) | `runpool-vX.Y.Z-aarch64-unknown-linux-musl.tar.gz` |
| macOS Apple Silicon | `runpool-vX.Y.Z-aarch64-apple-darwin.tar.gz` |
| macOS Intel | `runpool-vX.Y.Z-x86_64-apple-darwin.tar.gz` |

```sh
# Linux / macOS (example: Linux x64; set V to the release you want)
V=vX.Y.Z; T=x86_64-unknown-linux-musl
curl -fLO https://github.com/yuma-seno/runpool/releases/download/$V/runpool-$V-$T.tar.gz
curl -fL https://github.com/yuma-seno/runpool/releases/download/$V/SHA256SUMS | grep $T | sha256sum -c -   # macOS: shasum -a 256 -c -
tar xzf runpool-$V-$T.tar.gz && sudo install runpool-$V-$T/runpool /usr/local/bin/
```

```powershell
# Windows: unzip, then put runpool.exe on your PATH
Expand-Archive runpool-vX.Y.Z-x86_64-pc-windows-msvc.zip -DestinationPath .
```

Or build from source: `cargo install --git https://github.com/yuma-seno/runpool`.

### Beta: what has not been verified

runpool is beta. These have not been confirmed on a real machine:

- Windows: `install.ps1`, `runpool install`, `runpool update` and `runpool uninstall` (waiting for a person to check).
- macOS: install, update and uninstall.
- Linux is a musl build. Where `systemctl --user` is not available, autostart falls back to xdg-autostart. `loginctl enable-linger` is not run for you; runpool only tells you to run it.

## Quick start

1. Install with the one-liner above.
2. **Windows / macOS** (settings window): open the settings window, add a repository (`owner/repo`). When the add succeeds, the token prompt opens; paste the token there (see [Token](#token)).
3. **Linux** (the release has no settings window):

   ```sh
   runpool repo add <owner/repo>
   runpool token set <owner/repo>     # prompts for the token
   ```

4. Check and use it:

   ```sh
   runpool up                         # keep 4 runners alive
   runpool status                     # from another terminal
   ```

In your workflow: `runs-on: [self-hosted, runpool]` (any label set in `labels`).

Alternatives: `runpool init` writes a template `runpool.toml` you can edit by hand, and the `GITHUB_TOKEN` environment variable (`export GITHUB_TOKEN=github_pat_...`) supplies the token without storing it.

### Update and uninstall

```sh
runpool update --check    # report whether a newer release exists
runpool update            # install the newer release
runpool uninstall         # remove the program; settings and tokens stay, and what was left is printed
runpool uninstall --purge # also remove the settings, the keychain entries and tokens.json
```

### Token

Fine-grained PAT, kept on the host only:

| Target | Permission |
|---|---|
| repository | Repository permissions → **Administration: Read and write** |
| organization | Organization permissions → **Self-hosted runners: Read and write** |

## Images

Default: `myoung34/github-runner:ubuntu-noble` (runner + a minimal toolset). Its own entrypoint (`/entrypoint.sh`) has no JIT support, so for this image runpool adds `--user runner --entrypoint /actions-runner/run.sh` to `docker run` (the runner refuses to run as root). A `--user`/`--entrypoint` in `extra_args` overrides these.

**Custom images** (via `image` or `dockerfile`) get no such args: the container must start `run.sh` with `ACTIONS_RUNNER_INPUT_JITCONFIG` set, as a non-root user.

```toml
[[repo]]
repo = "OWNER/REPO"
image = "ghcr.io/me/my-runner:1"        # the container must start run.sh with ACTIONS_RUNNER_INPUT_JITCONFIG set
# or
dockerfile = "examples/Dockerfile"       # built on `up`, used instead of `image`
build_context = "examples"               # optional
```

A complete sample is `examples/runpool.toml`.

or `runpool up --dockerfile path/to/Dockerfile`. The tag is derived from the Dockerfile's content, so edits rebuild and unchanged files hit the layer cache.
`examples/Dockerfile` is a thin layer on top of the default image that also sets `USER runner` and `ENTRYPOINT ["/actions-runner/run.sh"]`. For an image closer to GitHub-hosted `ubuntu-latest`, base your Dockerfile on `catthehacker/ubuntu:full-*` (very large, ~20 GB) plus the [actions/runner](https://github.com/actions/runner) release tarball.

**Images for jobs that use external tools (e.g. Atomaton).** Those jobs need `setfacl`, Node 24 and a global npm prefix (`/usr/local`) that the non-root `runner` user can write. `examples/Dockerfile` adds `acl` and Node 24 (official checksummed tarball) and makes `/usr/local/bin` and `/usr/local/lib/node_modules` writable by `runner`; point `dockerfile` at it (or a copy). A resident `runpool` builds the Dockerfile when a pool starts and when its configuration changes; a failed build marks the pool `failed` with the build error in `status`. `runpool repo set <repo> --dockerfile <path>` sets it without editing the file (the path is stored absolute).

To check the tools inside the image, run a loop, because under `sh` (dash) `command -v a b c` looks only at the first name: `docker run --rm --entrypoint sh <image> -c 'for c in setfacl npm node; do command -v $c; done'`. Use `type -a node` to see every location of one command (`command -v -a` is not portable).

Safety notes for such images:

- Do not register public repositories: anyone can open a pull request that runs code in your container.
- Do not pass the Docker socket or host directories into the container (`extra_args`, volumes); that hands the job the host.
- Do not pass tokens into the container. runpool gives it only the one-time JIT config.

The JIT config is exposed to the container as `$ACTIONS_RUNNER_INPUT_JITCONFIG` (change with `jit_env`). If your image needs a different entry command, set `command = [...]`.

## Commands

| Command | |
|---|---|
| `runpool init [--force]` | write a template `runpool.toml` |
| `runpool up` (alias `run`) | run the pool in the foreground; flags: `--dockerfile`, `--build-context`, `--image`, `--size`, `--engine` |
| `runpool status [--repo R]` | the resident process and each pool's slots, phases, job counts, last errors; without the resident process: the configuration and any `up` state (`runpool.state.json`), reported as "not running" |
| `runpool logs [--repo R] [-f] [--tail N]` | the resident process's log (`--repo` keeps lines that mention it) |
| `runpool doctor` | checks: config, container engine present/running, resident process, a token per enabled repo (never the value), file permissions, images. Each is `{name, ok, detail, hint}`; exit 1 if any fails |
| `runpool config get [KEY]` / `set KEY VALUE [--dry-run]` / `path` / `validate` | keys: `engine`, `backoff.min_secs`, `repo.<owner/name>.<field>`; `set` re-writes the file (comments are dropped) and does nothing when the value is already set |

Every command takes `--json`: stdout is JSON only (logs go to stderr) and failures are `{"error":{"code","message","hint"}}`. Exit codes: 0 ok, 1 failure (or a failed `doctor`), 2 bad arguments / invalid configuration, 3 not found, resident process not running, or a change saved but not applied, 4 authentication.

`-c/--config` selects another config file. `RUST_LOG=debug` for more logs. Run under systemd / launchd / Task Scheduler for always-on use.

### Logon start

`runpool service install` registers the binary that ran it, so run it from the installed copy (for example `%LOCALAPPDATA%\Programs\runpool\runpool.exe`), not from `target\release` or a temp directory. `install` and `service status` warn about such a path, `service status` prints the registered command, and `runpool doctor` fails the `service_exe` check when the registered path is in a build/temp directory, missing, or differs from the running binary.

Manual check on a real Windows machine (automated tests cannot sign out):

1. `runpool service install`, then `runpool service status`: the command shows the installed path, no warnings.
2. Sign out and sign back in.
3. `runpool service status`: `running`; `runpool doctor`: `service_exe` and `resident` are `ok`.
4. `runpool service uninstall` when done.

### Tray icon (`gui` build)

`cargo build --release --features gui` adds a tray icon to the resident process (`runpool` without a subcommand; `--headless` turns it off). The default build has no GUI code or dependencies. The icon is green (running), yellow (a repo failing or draining, or quitting), grey (paused, or nothing enabled) or red (every enabled repo failed). The menu has a status line, a check item per repo (applied at once), Pause all / Resume all (drains every pool without editing the config), Open settings (runs `runpool __settings` as a child process; a second window is not opened while one is running; not implemented yet), Open log file (`<data dir>/runpool/runpool.log`) and Quit (drains, then exits).

On Linux the tray is a StatusNotifierItem over D-Bus (no GTK needed). Without a tray host (GNOME without the AppIndicator extension) or without a graphical session the process runs headless, and `runpool doctor` shows a failing `tray` check saying why.

**Windows console.** The executable stays a console program, so the CLI, pipes and exit codes work. A `gui` resident process that is the only process on its console (started from Explorer or the logon task) detaches from it with `FreeConsole()`; started from a shell it keeps the console, runs in the foreground and Ctrl+C drains. Subcommands never detach. At logon the console window of the Task Scheduler entry can still flash briefly before the process detaches. To avoid the flash, point the task's action at a launcher that starts the console program hidden, for example `wscript.exe launch.vbs` with `CreateObject("WScript.Shell").Run """C:\path\to\runpool.exe""", 0, False` in `launch.vbs` (a manual edit in Task Scheduler; `runpool service install` does not do it). Not "Run whether user is logged on or not": that task has no desktop, so no tray. These options have not been tried on a real machine.

## Notes & limits

- One runpool instance per host. Startup cleanup only removes the containers (label `runpool.pool`) and offline registrations of its own pool.
- Mounting `/var/run/docker.sock` through `extra_args` gives jobs control of the host's Docker — only do that for trusted repositories.
- Public repositories: self-hosted runners on public repos run untrusted PR code; prefer private repos.

## Development

```sh
cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check
```

Where things live:

- `src/` is the crate source. Code only the `gui` feature needs goes in `src/gui/`; the view-model that is tested without the `gui` feature stays directly in `src/` (`settings_model.rs`).
- `examples/` holds the samples this README points to.
- `.github/atomaton/` is this project's Atomaton configuration.
- `.github/atomaton-runtime/` and `.github/workflows/` are generated; do not edit them by hand.

This repository uses [Atomaton](https://github.com/yuma-seno/atomaton-template): open an issue whose first line is `/atomaton` to hand work to the agents (see `.github/atomaton/README.md`). Releases are cut by pushing a `vX.Y.Z` tag (see `.github/workflows/release.yml`).

MIT licensed.
