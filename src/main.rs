mod api;
mod auth;
mod cache;
mod cmds;
mod config;
mod config_cmd;
mod daemon;
mod daemon_client;
mod engine;
mod github;
#[cfg(feature = "gui")]
mod gui;
mod holders;
mod hook;
mod install;
mod isolation;
mod limits;
mod logbuf;
mod output;
mod pathenv;
mod pool;
mod proc;
mod repo;
mod resident;
mod runtime;
mod service;
mod settings_model;
mod state;
mod token;
mod update;
mod wall;

use anyhow::{bail, Context, Result};
use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::watch;

#[derive(Parser)]
#[command(
    name = "runpool",
    version,
    about = "Resident pool of ephemeral GitHub Actions self-hosted runners (Docker/Podman, JIT config)"
)]
struct Cli {
    /// Path to the TOML configuration (default: `runpool.toml` for `init`/`up`/`status`, the
    /// per-user `config.toml` for the resident process).
    #[arg(short, long, global = true)]
    config: Option<PathBuf>,
    /// Run the resident process without a tray icon (always the case in builds without the
    /// `gui` feature).
    #[arg(long)]
    headless: bool,
    /// Machine-readable output: JSON only on stdout, logs on stderr.
    #[arg(long, global = true)]
    json: bool,
    /// Without a subcommand `runpool` starts the resident process.
    #[command(subcommand)]
    cmd: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Write a template runpool.toml.
    Init {
        #[arg(long)]
        force: bool,
    },
    /// Run the pool in the foreground until Ctrl+C / SIGTERM.
    #[command(alias = "run")]
    Up(UpArgs),
    /// Show the resident process and its pools (without it: the configuration and any `up` state).
    Status {
        /// Only this repo (`owner/name` or org).
        #[arg(long)]
        repo: Option<String>,
    },
    /// Show the resident process's log.
    Logs {
        /// Only lines that mention this repo (`owner/name` or org).
        #[arg(long)]
        repo: Option<String>,
        /// Keep printing new lines (with --json: one `{"line": ...}` object per line).
        #[arg(short, long)]
        follow: bool,
        /// How many of the newest lines to start with.
        #[arg(long, default_value_t = 100)]
        tail: usize,
    },
    /// Drain the resident process and wait for it to exit (forced after the timeout).
    Stop {
        /// Seconds to wait for the drain before forcing it (busy jobs are then killed).
        #[arg(long, default_value_t = service::DEFAULT_STOP_TIMEOUT_SECS)]
        timeout: u64,
    },
    /// Check the container engine, resident process, tokens, file permissions and images.
    Doctor,
    /// Read or change the configuration file.
    #[command(subcommand)]
    Config(config_cmd::ConfigCmd),
    /// Manage the stored GitHub token (OS keyring).
    #[command(subcommand)]
    Token(token::TokenCmd),
    /// Register the resident process to start at logon (per user).
    #[command(subcommand)]
    Service(service::ServiceCmd),
    /// Copy this executable to the per-user install location, put it on PATH and start the
    /// resident process at logon.
    Install,
    /// Install the latest release (its checksum is verified first) and restart the resident process.
    Update {
        /// Only compare versions and say whether an update exists.
        #[arg(long)]
        check: bool,
    },
    /// Stop and unregister the resident process, undo the PATH change and delete this executable.
    Uninstall {
        /// Also delete the settings, runtime files and stored tokens.
        #[arg(long)]
        purge: bool,
    },
    /// Open the settings window (needs a `gui` build; it talks to the running resident process).
    Open,
    /// The settings window; the tray starts it as a child process of this executable.
    #[command(name = "__settings", hide = true)]
    Settings,
    /// Manage the configured repositories (through the resident process when it runs).
    #[command(subcommand)]
    Repo(repo::RepoCmd),
}

#[derive(Args)]
struct UpArgs {
    /// Build this Dockerfile before starting and run it instead of `container.image`.
    #[arg(long)]
    dockerfile: Option<PathBuf>,
    /// Build context for --dockerfile (default: the Dockerfile's directory).
    #[arg(long)]
    build_context: Option<PathBuf>,
    /// Override the repo's `image`.
    #[arg(long)]
    image: Option<String>,
    /// Which [[repo]] to run (`owner/name` or org); default: the first enabled one.
    #[arg(long)]
    repo: Option<String>,
    /// Override the repo's `size`.
    #[arg(long)]
    size: Option<usize>,
    /// Override `engine` (auto|docker|podman).
    #[arg(long)]
    engine: Option<String>,
}

fn main() {
    let logs = logbuf::LogBuffer::new();
    {
        use tracing_subscriber::layer::SubscriberExt;
        use tracing_subscriber::util::SubscriberInitExt;
        tracing_subscriber::registry()
            .with(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| "info".into()),
            )
            .with(
                tracing_subscriber::fmt::layer()
                    .with_target(false)
                    .with_writer(std::io::stderr),
            )
            .with(logbuf::LogLayer(logs.clone()))
            .init();
    }
    let cli = match Cli::try_parse() {
        Ok(c) => c,
        Err(e) => {
            // Help/version print normally; real usage errors honour --json.
            let json = std::env::args().any(|a| a == "--json");
            if json && e.use_stderr() {
                let msg = e.render().to_string();
                output::print_error(true, &output::CliError::bad_args(msg.trim()));
                std::process::exit(output::EXIT_BAD_ARGS);
            }
            e.exit()
        }
    };
    let json = cli.json;
    if let Err(e) = real_main(cli, logs) {
        let e = output::classify(e);
        output::print_error(json, &e);
        std::process::exit(e.exit);
    }
}

fn real_main(cli: Cli, logs: Arc<logbuf::LogBuffer>) -> Result<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let legacy_path = cli
        .config
        .clone()
        .unwrap_or_else(|| PathBuf::from("runpool.toml"));
    match cli.cmd {
        Some(Cmd::Init { force }) => init(&legacy_path, force),
        Some(Cmd::Up(args)) => rt.block_on(up(&legacy_path, args)),
        Some(Cmd::Status { repo }) => {
            // `status` has always read ./runpool.toml; the per-user file is the fallback.
            let path = match cli.config {
                Some(p) => p,
                None if legacy_path.exists() => legacy_path,
                None => user_config_path()?,
            };
            let resident = locate_resident();
            let out = rt.block_on(cmds::status(resident.as_ref(), &path, repo.as_deref()))?;
            finish(cli.json, out)
        }
        Some(Cmd::Logs { repo, follow, tail }) => {
            let resident = locate_resident();
            if follow {
                let client = resident.ok_or_else(cmds::not_running)?;
                return rt.block_on(follow_logs(&client, repo.as_deref(), tail, cli.json));
            }
            let out = rt.block_on(cmds::logs(resident.as_ref(), repo.as_deref(), tail))?;
            finish(cli.json, out)
        }
        Some(Cmd::Stop { timeout }) => {
            let client = locate_resident().ok_or_else(cmds::not_running)?;
            let timeout = std::time::Duration::from_secs(timeout);
            finish(cli.json, rt.block_on(cmds::stop(&client, timeout))?)
        }
        Some(Cmd::Doctor) => {
            let dir = auth::config_dir()?;
            let runtime = runtime::RuntimeFiles::new(runtime::RuntimeFiles::default_dir()?);
            let store = tokio::task::block_in_place(|| auth::select_store(&dir));
            let env = cmds::DoctorEnv {
                config_path: match cli.config {
                    Some(p) => p,
                    None => user_config_path()?,
                },
                resident: locate_resident(),
                engine: cmds::RealEngine,
                store: store.as_ref(),
                env_token: std::env::var(auth::ENV_VAR).ok(),
                config_dir: dir,
                key_path: runtime.key_path(),
                registered_exe: service::registered_exe(),
                running_exe: std::env::current_exe().ok(),
                tray_note: std::fs::read_to_string(runtime.dir().join(resident::TRAY_NOTE)).ok(),
            };
            let out = rt.block_on(cmds::doctor(&env));
            finish(cli.json, out)
        }
        Some(Cmd::Config(cmd)) => {
            let path = match cli.config {
                Some(p) => p,
                None => user_config_path()?,
            };
            finish(cli.json, config_cmd::run(cmd, &path)?)
        }
        Some(Cmd::Token(cmd)) => {
            let (value, human) = rt.block_on(token::run(cmd))?;
            output::print_ok(cli.json, &value, &human);
            Ok(())
        }
        Some(Cmd::Service(cmd)) => {
            let (value, human) = rt.block_on(service::run(cmd, cli.config))?;
            output::print_ok(cli.json, &value, &human);
            Ok(())
        }
        Some(Cmd::Install) => {
            let was_running = rt.block_on(service::probe_running());
            let (value, human) = install::install(was_running, rt.handle(), cli.json)?;
            output::print_ok(cli.json, &value, &human);
            Ok(())
        }
        Some(Cmd::Update { check }) => {
            let (value, human) = rt.block_on(update::run(check, cli.json))?;
            output::print_ok(cli.json, &value, &human);
            Ok(())
        }
        Some(Cmd::Uninstall { purge }) => {
            let (value, human) = install::uninstall(purge, cli.json)?;
            output::print_ok(cli.json, &value, &human);
            Ok(())
        }
        #[cfg(feature = "gui")]
        Some(Cmd::Settings | Cmd::Open) => gui::run_settings(),
        #[cfg(not(feature = "gui"))]
        Some(Cmd::Settings | Cmd::Open) => {
            bail!("this build has no settings window (build with `--features gui`)")
        }
        Some(Cmd::Repo(cmd)) => {
            let env = repo::Env::from_env(cli.config)?;
            let out = rt.block_on(repo::run(cmd, &env))?;
            repo::emit(cli.json, &out);
            if out.exit != 0 {
                std::process::exit(out.exit);
            }
            Ok(())
        }
        None => {
            let opts = resident::Options {
                config_path: match cli.config {
                    Some(p) => p,
                    None => {
                        config::config_path().context("cannot determine the config directory")?
                    }
                },
                runtime: runtime::RuntimeFiles::new(runtime::RuntimeFiles::default_dir()?),
                logs,
                tray_note: None,
                #[cfg(feature = "gui")]
                tray: None,
            };
            #[cfg(feature = "gui")]
            if !cli.headless {
                return gui::run(opts, rt);
            }
            // Headless: the runtime lives on its own thread and this one just waits.
            std::thread::Builder::new()
                .name("runpool-runtime".into())
                .spawn(move || rt.block_on(resident::run(opts)))?
                .join()
                .map_err(|_| anyhow::anyhow!("the resident runtime panicked"))?
        }
    }
}

fn init(path: &std::path::Path, force: bool) -> Result<()> {
    if path.exists() && !force {
        bail!(
            "{} already exists (use --force to overwrite)",
            path.display()
        );
    }
    std::fs::write(path, config::TEMPLATE)?;
    println!(
        "wrote {}\nnext: edit `repo`, export your PAT (GITHUB_TOKEN), then `runpool up`",
        path.display()
    );
    Ok(())
}

async fn up(path: &std::path::Path, args: UpArgs) -> Result<()> {
    let mut cfg = config::Config::load(path)?;
    if let Some(e) = args.engine {
        cfg.engine = e;
    }
    let mut repo = cfg.select(args.repo.as_deref())?.clone();
    if let Some(d) = args.dockerfile {
        repo.dockerfile = Some(d);
    }
    if let Some(c) = args.build_context {
        repo.build_context = Some(c);
    }
    if let Some(i) = args.image {
        repo.image = i;
    }
    if let Some(s) = args.size {
        repo.size = s;
    }
    let backoff = cfg.backoff.clone();
    let state_path = cfg.state_file.clone().context("state_file unset")?;
    cfg.repos = vec![repo.clone()];
    cfg.validate()?;

    let token = daemon::resolve_token(auth::select_store(&auth::config_dir()?).as_ref(), &repo)?;
    let gh = github::GitHub::new(&repo.api_url, repo.scope()?, token)?;
    let engine = engine::Engine::detect(&cfg.engine).await?;
    isolation::check_engine(&repo, &engine)?;

    let image = match &repo.dockerfile {
        Some(df) => engine.build(df, repo.build_context.as_deref()).await?,
        None => repo.image.clone(),
    };

    let cache_dir = match cache::enabled(&repo) {
        Some((c, _)) => cache::data_dir(
            c,
            state_path.parent().unwrap_or(std::path::Path::new(".")),
            &repo.display_name(),
        ),
        None => Default::default(),
    };
    let st = state::State::new(state_path, repo.size, engine.bin(), &image);
    // `up` runs this one pool, so it has the machine to itself.
    let size = repo.size;
    let pool = Arc::new(pool::Pool {
        cache_dir,
        host: pool::host_name(),
        cfg: repo,
        backoff,
        gh,
        engine,
        image,
        state: std::sync::Arc::new(st),
        cache_up: Default::default(),
        runners: Arc::new(size.into()),
        watch: Default::default(),
    });

    let (tx, rx) = watch::channel(pool::RUN);
    tokio::spawn(async move {
        wait_signal().await;
        tracing::info!("shutting down: draining (busy runners finish; Ctrl+C again to force)");
        let _ = tx.send(pool::DRAIN);
        wait_signal().await;
        tracing::warn!("forcing stop");
        let _ = tx.send(pool::FORCE);
        // Keep the sender alive so receivers do not see a closed channel.
        std::future::pending::<()>().await;
    });
    pool.run(rx).await
}

async fn wait_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = term.recv() => {} }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

fn user_config_path() -> Result<PathBuf> {
    config::config_path().context("cannot determine the config directory")
}

fn locate_resident() -> Option<daemon_client::DaemonClient> {
    let dir = runtime::RuntimeFiles::default_dir().ok()?;
    daemon_client::DaemonClient::locate(&runtime::RuntimeFiles::new(dir)).ok()
}

/// Print a command's result; a non-zero exit code stands for a report, not an error.
fn finish(json: bool, out: output::Outcome) -> Result<()> {
    output::print_ok(json, &out.value, &out.human);
    if out.exit != 0 {
        std::process::exit(out.exit);
    }
    Ok(())
}

async fn follow_logs(
    client: &daemon_client::DaemonClient,
    repo: Option<&str>,
    tail: usize,
    json: bool,
) -> Result<()> {
    client
        .follow_logs(tail, |line| {
            if repo.is_some_and(|r| !line.contains(r)) {
                return;
            }
            if json {
                println!("{}", serde_json::json!({ "line": line }));
            } else {
                println!("{line}");
            }
        })
        .await
        .map_err(|e| anyhow::Error::new(cmds::client_err(e)))
}
