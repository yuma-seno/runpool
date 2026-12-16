//! The tray icon of the resident process (feature `gui`).
//!
//! The main thread runs the winit event loop (macOS requires it) and owns the tray; the
//! tokio runtime that is the resident process runs on a background thread. They meet in a
//! [`Link`]: the daemon side publishes a [`TrayState`] on a watch channel, and the tray side
//! sends back [`Action`]s from the menu. Nothing goes through HTTP.

mod app;
mod client;
mod console;
mod host;
mod icon;
pub mod model;
mod settings;

pub use settings::run as run_settings;

use crate::daemon::{Daemon, PoolFactory};
use crate::logbuf::LogBuffer;
use crate::resident;
use crate::runtime::RuntimeFiles;
use anyhow::Result;
use model::{Action, Phase, RepoView, TrayState};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, watch, Notify};
use winit::event_loop::{EventLoop, EventLoopProxy};

/// Events the event loop receives from other threads.
pub enum UiEvent {
    /// The resident process owns the instance lock and its daemon runs: show the tray.
    Ready,
    /// The watch channel has a new state.
    State,
    /// A menu item was clicked (its id).
    Menu(String),
    /// The resident process has ended.
    Exit,
}

/// The daemon's half of the connection, passed to `resident::run`.
pub struct Link {
    state: watch::Sender<TrayState>,
    actions: mpsc::UnboundedReceiver<Action>,
    proxy: EventLoopProxy<UiEvent>,
    log_path: PathBuf,
}

/// The file "Open log file" opens; the resident process appends its log lines to it.
fn log_path(runtime: &RuntimeFiles) -> PathBuf {
    runtime.dir().join("runpool.log")
}

impl Link {
    /// Start publishing the daemon's state, executing menu actions and writing the log file,
    /// then tell the event loop to show the tray. Call from the runtime.
    pub fn attach<F: PoolFactory>(self, daemon: Arc<Daemon<F>>) {
        let Link {
            state,
            mut actions,
            proxy,
            log_path,
        } = self;
        tokio::spawn(write_log_file(daemon.logs.clone(), log_path));
        let refresh = Arc::new(Notify::new());
        tokio::spawn({
            let (daemon, refresh, proxy) = (daemon.clone(), refresh.clone(), proxy.clone());
            async move {
                loop {
                    let next = snapshot(&daemon).await;
                    let changed = state.send_if_modified(|s| {
                        let differs = *s != next;
                        if differs {
                            *s = next;
                        }
                        differs
                    });
                    if changed {
                        let _ = proxy.send_event(UiEvent::State);
                    }
                    tokio::select! {
                        _ = tokio::time::sleep(Duration::from_secs(1)) => {}
                        _ = refresh.notified() => {}
                    }
                }
            }
        });
        tokio::spawn(async move {
            while let Some(action) = actions.recv().await {
                execute(&daemon, action).await;
                refresh.notify_one();
            }
        });
        let _ = proxy.send_event(UiEvent::Ready);
    }
}

async fn snapshot<F: PoolFactory>(daemon: &Arc<Daemon<F>>) -> TrayState {
    TrayState {
        repos: daemon
            .repos()
            .await
            .into_iter()
            .map(|r| RepoView {
                phase: Phase::from_state(r.state),
                failing_slots: r
                    .slots
                    .iter()
                    .filter(|s| s.consecutive_failures > 0)
                    .count(),
                size: r.size,
                running: r.slots.iter().filter(|s| s.phase == "running").count(),
                id: r.id,
                enabled: r.enabled,
            })
            .collect(),
        paused: daemon.is_paused().await,
        quitting: daemon.is_shutting_down(),
    }
}

async fn execute<F: PoolFactory>(daemon: &Arc<Daemon<F>>, action: Action) {
    match action {
        Action::SetEnabled { id, enabled } => match daemon.set_enabled(&id, enabled, true).await {
            Ok(r) => r
                .warnings
                .iter()
                .for_each(|w| tracing::warn!(repo = %id, "{w}")),
            Err(e) => {
                tracing::warn!(repo = %id, error = ?e, "could not change the repo from the tray")
            }
        },
        Action::Pause => daemon.set_paused(true).await,
        Action::Resume => daemon.set_paused(false).await,
        Action::Quit => daemon.request_shutdown(false),
        // Handled by the tray itself.
        Action::OpenSettings | Action::OpenLog => {}
    }
}

/// Keep `path` equal to the log the CLI shows, so a file exists for the tray to open.
async fn write_log_file(logs: Arc<LogBuffer>, path: PathBuf) {
    use std::io::Write;
    const ROTATE_AT: u64 = 5 * 1024 * 1024;
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > ROTATE_AT) {
        let _ = std::fs::rename(&path, path.with_extension("log.old"));
    }
    let open = || {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
    };
    let Ok(mut file) = open() else {
        tracing::warn!(path = %path.display(), "cannot write the log file");
        return;
    };
    let (_, mut rx) = logs.tail_and_subscribe(0);
    loop {
        match rx.recv().await {
            Ok(line) => {
                let _ = writeln!(file, "{line}");
            }
            Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
            Err(_) => return,
        }
    }
}

/// Write what `doctor` reports about the tray. Only the instance that holds the lock calls it.
fn write_note(runtime: &Path, note: &str) {
    let _ = std::fs::write(runtime.join(resident::TRAY_NOTE), note);
}

/// Run the resident process with a tray icon: the event loop here, the runtime on its own
/// thread. Falls back to the headless process, saying why in `doctor`, when there is no tray.
pub fn run(mut opts: resident::Options, rt: tokio::runtime::Runtime) -> Result<()> {
    // First, before the runtime can start any engine child: a child attached to the console
    // that is freed afterwards dies with 0xc000013a.
    console::detach_if_alone();
    let setup = host::tray_host().and_then(|()| {
        let mut builder = EventLoop::<UiEvent>::with_user_event();
        #[cfg(target_os = "macos")]
        {
            use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
            // No Dock icon: the tray is the whole UI.
            builder.with_activation_policy(ActivationPolicy::Accessory);
        }
        builder.build().map_err(|e| format!("no event loop: {e}"))
    });
    let event_loop = match setup {
        Ok(l) => l,
        Err(reason) => {
            tracing::warn!(%reason, "no tray: running headless");
            opts.tray_note = Some(format!("headless: {reason}"));
            return rt.block_on(resident::run(opts));
        }
    };
    let proxy = event_loop.create_proxy();
    let (state_tx, state_rx) = watch::channel(TrayState::default());
    let (action_tx, action_rx) = mpsc::unbounded_channel();
    let runtime_dir = opts.runtime.dir().to_path_buf();
    let log_path = log_path(&opts.runtime);
    opts.tray = Some(Link {
        state: state_tx,
        actions: action_rx,
        proxy: proxy.clone(),
        log_path: log_path.clone(),
    });
    muda::MenuEvent::set_event_handler(Some(std::sync::Arc::new({
        let proxy = proxy.clone();
        move |e: muda::MenuEvent| {
            let _ = proxy.send_event(UiEvent::Menu(e.id.0));
        }
    })));

    let runtime = std::thread::Builder::new()
        .name("runpool-runtime".into())
        .spawn(move || {
            let r = rt.block_on(resident::run(opts));
            let _ = proxy.send_event(UiEvent::Exit);
            r
        })?;
    let mut tray = app::App::new(state_rx, action_tx, runtime_dir, log_path);
    if let Err(e) = event_loop.run_app(&mut tray) {
        tracing::warn!(error = %e, "the tray event loop failed; continuing headless");
    }
    // Without a tray (it could not be created) the resident process carries on headless.
    runtime
        .join()
        .map_err(|_| anyhow::anyhow!("the resident runtime panicked"))?
}
