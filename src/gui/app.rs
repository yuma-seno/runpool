//! The tray on the main thread: builds the icon and menu from the model and turns clicks
//! into actions.

use super::model::{self, Action, IconState, Item, TrayState};
use super::{host, icon, write_note, UiEvent};
use muda::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use std::path::PathBuf;
use std::process::Child;
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, watch};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use winit::application::ApplicationHandler;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::WindowId;

/// How often the settings child is checked: a closed window must enable the menu item again.
const TICK: Duration = Duration::from_secs(1);

pub struct App {
    state: watch::Receiver<TrayState>,
    actions: mpsc::UnboundedSender<Action>,
    runtime_dir: PathBuf,
    log_path: PathBuf,
    tray: Option<TrayIcon>,
    /// What the tray currently shows, so an unchanged state touches nothing.
    shown: Option<(IconState, Vec<Item>)>,
    settings: Option<Child>,
    /// The last attempt to start the settings window failed; the menu points at the log.
    settings_failed: bool,
}

impl App {
    pub fn new(
        state: watch::Receiver<TrayState>,
        actions: mpsc::UnboundedSender<Action>,
        runtime_dir: PathBuf,
        log_path: PathBuf,
    ) -> Self {
        Self {
            state,
            actions,
            runtime_dir,
            log_path,
            tray: None,
            shown: None,
            settings: None,
            settings_failed: false,
        }
    }

    fn settings_open(&mut self) -> bool {
        if let Some(child) = &mut self.settings {
            if matches!(child.try_wait(), Ok(None)) {
                return true;
            }
            self.settings = None;
        }
        false
    }

    fn open_settings(&mut self) {
        if self.settings_open() {
            return;
        }
        let spawned = std::env::current_exe()
            .and_then(|exe| crate::proc::detached_command(exe).arg("__settings").spawn());
        self.settings_failed = spawned.is_err();
        match spawned {
            Ok(child) => self.settings = Some(child),
            Err(e) => tracing::warn!(error = %e, "could not open the settings window"),
        }
    }

    fn create_tray(&mut self) -> Result<(), String> {
        let state = self.state.borrow().clone();
        let (icon_state, items) = (model::icon_state(&state), model::menu(&state, false, false));
        let tray = TrayIconBuilder::new()
            .with_icon(to_icon(icon_state)?)
            .with_tooltip(format!("runpool: {}", model::status_line(&state)))
            .with_menu(Box::new(build_menu(&items)?))
            .build()
            .map_err(|e| e.to_string())?;
        self.tray = Some(tray);
        self.shown = Some((icon_state, items));
        Ok(())
    }

    /// Bring the icon, tooltip and menu in line with the model.
    fn refresh(&mut self) {
        let settings_open = self.settings_open();
        let settings_failed = self.settings_failed;
        let Some(tray) = &self.tray else { return };
        let state = self.state.borrow().clone();
        let next = (
            model::icon_state(&state),
            model::menu(&state, settings_open, settings_failed),
        );
        if self.shown.as_ref() == Some(&next) {
            return;
        }
        if self.shown.as_ref().map(|s| s.0) != Some(next.0) {
            match to_icon(next.0) {
                Ok(i) => {
                    let _ = tray.set_icon(Some(i));
                }
                Err(e) => tracing::warn!(error = %e, "could not draw the tray icon"),
            }
        }
        match build_menu(&next.1) {
            Ok(menu) => tray.set_menu(Some(Box::new(menu))),
            Err(e) => tracing::warn!(error = %e, "could not build the tray menu"),
        }
        let _ = tray.set_tooltip(Some(format!("runpool: {}", model::status_line(&state))));
        self.shown = Some(next);
    }

    fn click(&mut self, id: &str) {
        match model::parse_id(id) {
            Some(Action::OpenSettings) => self.open_settings(),
            Some(Action::OpenLog) => {
                if let Err(e) = host::open_path(&self.log_path) {
                    tracing::warn!(error = %e, "could not open the log file");
                }
            }
            Some(action) => {
                let _ = self.actions.send(action);
            }
            None => {}
        }
        self.refresh();
    }
}

fn to_icon(state: IconState) -> Result<Icon, String> {
    Icon::from_rgba(icon::render(state), icon::SIZE, icon::SIZE).map_err(|e| e.to_string())
}

fn build_menu(items: &[Item]) -> Result<Menu, String> {
    let menu = Menu::new();
    for item in items {
        let appended = match item {
            Item::Label(text) => menu.append(&MenuItem::with_id("label", text, false, None)),
            Item::Separator => menu.append(&PredefinedMenuItem::separator()),
            Item::Check { id, text, checked } => menu.append(&CheckMenuItem::with_id(
                id.as_str(),
                text,
                true,
                *checked,
                None,
            )),
            Item::Button { id, text, enabled } => {
                menu.append(&MenuItem::with_id(id.as_str(), text, *enabled, None))
            }
        };
        appended.map_err(|e| e.to_string())?;
    }
    Ok(menu)
}

impl ApplicationHandler<UiEvent> for App {
    fn resumed(&mut self, _: &ActiveEventLoop) {}

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}

    fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. }) {
            self.refresh();
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + TICK));
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UiEvent) {
        match event {
            UiEvent::Ready => match self.create_tray() {
                Ok(()) => write_note(&self.runtime_dir, "tray: shown"),
                Err(e) => {
                    tracing::warn!(error = %e, "no tray: running headless");
                    write_note(&self.runtime_dir, &format!("headless: {e}"));
                    // Ending the loop leaves the resident process running without a tray.
                    event_loop.exit();
                }
            },
            UiEvent::State => self.refresh(),
            UiEvent::Menu(id) => self.click(&id),
            UiEvent::Exit => event_loop.exit(),
        }
    }
}
