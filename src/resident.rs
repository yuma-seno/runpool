//! The resident process: single instance, owns the pools, serves the localhost API.

use crate::api;
use crate::auth;
use crate::config::{Backoff, Config};
use crate::daemon::{Daemon, RealPoolFactory};
use crate::daemon_client::DaemonClient;
use crate::logbuf::LogBuffer;
use crate::pool::FORCE;
use crate::runtime::{Endpoint, RuntimeFiles};
use anyhow::{Context, Result};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;

/// Written next to the runtime files for `doctor`: what the tray of this process is doing.
pub const TRAY_NOTE: &str = "tray.status";

pub struct Options {
    pub config_path: PathBuf,
    pub runtime: RuntimeFiles,
    pub logs: Arc<LogBuffer>,
    /// Why this process has no tray (`headless: <reason>`); `doctor` shows it.
    pub tray_note: Option<String>,
    /// The tray's connection to the daemon (builds with the `gui` feature).
    #[cfg(feature = "gui")]
    pub tray: Option<crate::gui::Link>,
}

/// A missing config file means "no repos yet": the API can add them.
fn load_or_empty(path: &std::path::Path) -> Result<Config> {
    if path.exists() {
        return Config::load(path);
    }
    Ok(Config {
        engine: "auto".into(),
        state_file: None,
        backoff: Backoff::default(),
        repos: vec![],
    })
}

pub async fn run(#[allow(unused_mut)] mut opts: Options) -> Result<()> {
    let Some(_lock) = opts.runtime.acquire_lock()? else {
        // Another resident process owns the pools: tell it and leave.
        match DaemonClient::locate(&opts.runtime) {
            Ok(c) => {
                let _ = c.activate().await;
            }
            Err(e) => tracing::warn!(error = %e, "could not reach the running instance"),
        }
        println!("runpool is already running");
        return Ok(());
    };

    let config = load_or_empty(&opts.config_path)?;
    let key = opts.runtime.write_key()?;
    let listener = api::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0)).await?;
    let port = listener.local_addr()?.port();

    // The keyring backend blocks on its own runtime (zbus); keep it off the
    // async worker, which would otherwise panic.
    let dir = auth::config_dir()?;
    let store = tokio::task::spawn_blocking(move || auth::select_store(&dir)).await?;
    let factory = RealPoolFactory {
        store,
        state_dir: opts.runtime.dir().join("state"),
    };
    let daemon = Daemon::new(factory, opts.config_path.clone(), config, opts.logs);
    daemon.start_enabled().await;
    if let Some(note) = &opts.tray_note {
        let _ = std::fs::write(opts.runtime.dir().join(TRAY_NOTE), note);
    }
    #[cfg(feature = "gui")]
    if let Some(link) = opts.tray.take() {
        link.attach(daemon.clone());
    }

    let server = tokio::spawn({
        let app = api::router(
            daemon.clone(),
            key,
            Arc::new(crate::token::Ctx::from_env()?),
        );
        async move { axum::serve(listener, app).await }
    });
    opts.runtime.write_endpoint(&Endpoint {
        port,
        pid: std::process::id(),
    })?;
    tracing::info!(port, config = %opts.config_path.display(), "runpool is running");

    tokio::select! {
        _ = crate::wait_signal() => {}
        _ = daemon.drain_requested() => {}
        r = server => {
            // The listener died; nothing can reach us any more.
            r.context("API task panicked")?.context("API server failed")?;
        }
    }
    tracing::info!("shutting down: draining (busy runners finish; Ctrl+C again to force)");
    // The API stays up while draining so `status` keeps working; it ends with the process.
    let drained = daemon.shutdown();
    tokio::pin!(drained);
    tokio::select! {
        _ = &mut drained => {}
        _ = async {
            tokio::select! {
                _ = crate::wait_signal() => {}
                _ = daemon.force_requested() => {}
            }
        } => {
            tracing::warn!("forcing stop");
            daemon.signal_all(FORCE).await;
            drained.await;
        }
    }
    opts.runtime.clear();
    let _ = std::fs::remove_file(opts.runtime.dir().join(TRAY_NOTE));
    Ok(())
}
