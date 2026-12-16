mod auth;
mod config;
mod engine;
mod github;
mod output;
mod pool;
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
    /// Path to the TOML configuration.
    #[arg(short, long, global = true, default_value = "runpool.toml")]
    config: PathBuf,
    /// Machine-readable output: JSON only on stdout, logs on stderr.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    cmd: Cmd,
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

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with_target(false)
        .with_writer(std::io::stderr)
        .init();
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
    if let Err(e) = real_main(cli).await {
        let e = output::classify(e);
        output::print_error(json, &e);
        std::process::exit(e.exit);
    }
}

async fn real_main(cli: Cli) -> Result<()> {
    match cli.cmd {
        Cmd::Init { force } => init(&cli.config, force),
        Cmd::Up(args) => up(&cli.config, args).await,
        Cmd::Status => status(&cli.config, cli.json),
        Cmd::Token(cmd) => {
            let (value, human) = token::run(cmd).await?;
            output::print_ok(cli.json, &value, &human);
            Ok(())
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
