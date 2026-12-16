mod api;
mod auth;
mod config;
mod daemon;
mod daemon_client;
mod engine;
mod github;
mod logbuf;
mod output;
mod pool;
mod repo;
mod resident;
mod runtime;
mod service;
mod state;
mod token;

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
    /// Show the state of a running pool.
    Status,
    /// Manage the stored GitHub token (OS keyring).
    #[command(subcommand)]
    Token(token::TokenCmd),
    /// Register the resident process to start at logon (per user).
    #[command(subcommand)]
    Service(service::ServiceCmd),
    /// Open the settings window of the running resident process (not available yet).
    Open,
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
        Some(Cmd::Status) => status(&legacy_path, cli.json),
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
        Some(Cmd::Open) => Err(service::open().into()),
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
            if !cli.headless && cfg!(feature = "gui") {
                tracing::warn!("tray UI is not implemented yet; running headless");
            }
            let opts = resident::Options {
                config_path: match cli.config {
                    Some(p) => p,
                    None => {
                        config::config_path().context("cannot determine the config directory")?
                    }
                },
                runtime: runtime::RuntimeFiles::new(runtime::RuntimeFiles::default_dir()?),
                logs,
            };
            // The runtime lives on its own thread so the main thread stays free for a tray
            // event loop (feature `gui`, later); today it just waits.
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

    let token = github::read_token(&repo.token_env)?;
    let gh = github::GitHub::new(&repo.api_url, repo.scope()?, token)?;
    let engine = engine::Engine::detect(&cfg.engine).await?;

    let image = match &repo.dockerfile {
        Some(df) => engine.build(df, repo.build_context.as_deref()).await?,
        None => repo.image.clone(),
    };

    let st = state::State::new(state_path, repo.size, engine.bin(), &image);
    let pool = Arc::new(pool::Pool {
        host: pool::host_name(),
        cfg: repo,
        backoff,
        gh,
        engine,
        image,
        state: st,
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

fn status(path: &std::path::Path, json: bool) -> Result<()> {
    let cfg = config::Config::load(path)?;
    let sp = cfg.state_file.context("state_file unset")?;
    let st = state::read(&sp)
        .with_context(|| format!("no state at {} - is `runpool up` running?", sp.display()))?;
    if json {
        println!("{}", serde_json::to_string_pretty(&st)?);
        return Ok(());
    }
    let now = state::now_secs();
    let age = now.saturating_sub(st.updated_at);
    let alive = age <= state::STALE_SECS;
    println!(
        "runpool pid {} | {} | {} | {}",
        st.pid,
        st.engine,
        st.image,
        if alive {
            "running".to_string()
        } else {
            format!("NOT RUNNING (last update {age}s ago)")
        }
    );
    println!("uptime: {}s", now.saturating_sub(st.started_at));
    println!(
        "{:<5} {:<12} {:<7} {:<6} {:<5} runner / last error",
        "slot", "phase", "for", "jobs", "fails"
    );
    for s in &st.slots {
        let tail = match (&s.last_error, &s.runner_name) {
            (Some(e), _) => format!("ERR {e}"),
            (None, Some(n)) => n.clone(),
            _ => "-".into(),
        };
        println!(
            "{:<5} {:<12} {:<7} {:<6} {:<5} {}",
            s.slot,
            s.phase,
            format!("{}s", now.saturating_sub(s.since)),
            s.completed_jobs,
            s.consecutive_failures,
            tail
        );
    }
    Ok(())
}
