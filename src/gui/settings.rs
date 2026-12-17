//! The settings window (`runpool __settings`). Thin on purpose: it renders
//! [`SettingsModel`] and forwards input as [`Command`]s to a worker thread that talks to the
//! resident process, so the UI thread never waits on the network. The process ends when the
//! window closes.

use super::client::UreqClient;
use crate::gui_model::{refresh_due, Command, SettingsModel, Snapshot, Source, REFRESH_MIN};
use crate::gui_model::{AddForm, Backend, MaskedBuffer, RepoRow};
use crate::runtime::RuntimeFiles;
use anyhow::{anyhow, Result};
use eframe::egui;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

const FONT: &[u8] = include_bytes!("fonts/NotoSans-Regular.ttf");
const REFRESH_EVERY: Duration = Duration::from_millis(1500);

pub fn run() -> Result<()> {
    let files = RuntimeFiles::new(RuntimeFiles::default_dir()?);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("runpool settings")
            .with_inner_size([680.0, 560.0])
            .with_min_inner_size([420.0, 320.0]),
        ..Default::default()
    };
    eframe::run_native(
        "runpool settings",
        options,
        Box::new(move |cc| {
            install_font(&cc.egui_ctx);
            Ok(Box::new(App::new(&cc.egui_ctx, files)))
        }),
    )
    .map_err(|e| anyhow!("the settings window failed: {e}"))
}

/// eframe is built without its default fonts, so without this nothing could be drawn.
fn install_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::empty();
    fonts
        .font_data
        .insert("noto-sans".into(), egui::FontData::from_static(FONT).into());
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .push("noto-sans".into());
    }
    ctx.set_fonts(fonts);
}

/// Runs commands one after the other and repaints the window after each reply.
fn spawn_worker(ctx: egui::Context, files: RuntimeFiles) -> (Sender<Command>, Receiver<Snapshot>) {
    let (cmd_tx, cmd_rx) = channel::<Command>();
    let (snap_tx, snap_rx) = channel();
    std::thread::spawn(move || {
        let client = UreqClient::new(files);
        let mut backend = Backend::default();
        for cmd in cmd_rx {
            if snap_tx.send(backend.run(&client, cmd)).is_err() {
                break;
            }
            ctx.request_repaint();
        }
    });
    (cmd_tx, snap_rx)
}

fn edit_form_of(row: &RepoRow) -> AddForm {
    let (image, dockerfile) = match &row.source {
        Source::Image(i) => (i.clone(), String::new()),
        Source::Dockerfile(d) => (String::new(), d.clone()),
    };
    AddForm {
        repo: row.id.clone(),
        size: row.size.to_string(),
        labels: row.labels.join(", "),
        image,
        dockerfile,
    }
}

/// Overwrite before dropping so the typed token does not linger in the allocation.
fn wipe(s: &mut String) {
    let n = s.len();
    s.clear();
    s.extend(std::iter::repeat_n('\0', n));
    s.clear();
}

struct App {
    model: SettingsModel,
    tx: Sender<Command>,
    rx: Receiver<Snapshot>,
    /// Commands sent and not answered yet; the periodic refresh waits for zero.
    in_flight: usize,
    last_refresh: Instant,
    /// The first reply has not arrived: nothing is known about the resident process yet.
    connecting: bool,
    /// The repository whose token field is open, and what has been typed into it.
    token_for: Option<String>,
    typed_token: String,
    /// The repository whose edit form is open and what has been typed into it. It lives here,
    /// not in the model, so the periodic refresh replacing the rows cannot overwrite it.
    edit: Option<(String, AddForm)>,
    /// The repository of the add that is in flight, for the public-repository question.
    adding: Option<String>,
    public_question: Option<(String, String)>,
}

impl App {
    fn new(ctx: &egui::Context, files: RuntimeFiles) -> Self {
        let (tx, rx) = spawn_worker(ctx.clone(), files);
        Self {
            model: SettingsModel::default(),
            tx,
            rx,
            in_flight: 0,
            last_refresh: Instant::now() - REFRESH_EVERY,
            connecting: true,
            token_for: None,
            typed_token: String::new(),
            edit: None,
            adding: None,
            public_question: None,
        }
    }

    fn send(&mut self, cmd: Command) {
        if self.tx.send(cmd).is_ok() {
            self.in_flight += 1;
            self.last_refresh = Instant::now();
        }
    }

    fn pump(&mut self, ctx: &egui::Context) {
        while let Ok(s) = self.rx.try_recv() {
            self.in_flight = self.in_flight.saturating_sub(1);
            self.connecting = false;
            if s.updated.is_some() && self.edit.as_ref().map(|e| &e.0) == s.updated.as_ref() {
                self.edit = None;
            }
            self.model.apply(s);
            if let Some(w) = self.model.public_warning.take() {
                let id = self.adding.take().unwrap_or_default();
                self.public_question = Some((id, w));
            }
        }
        if self.in_flight == 0 && refresh_due(self.last_refresh.elapsed(), REFRESH_EVERY) {
            self.send(Command::Refresh);
        }
        ctx.request_repaint_after(REFRESH_MIN);
    }

    fn add_form(&mut self, ui: &mut egui::Ui) {
        ui.heading("Add a repository");
        let f = &mut self.model.add_form;
        egui::Grid::new("add").num_columns(2).show(ui, |ui| {
            ui.label("Repository");
            ui.text_edit_singleline(&mut f.repo);
            ui.end_row();
            ui.label("Image");
            ui.text_edit_singleline(&mut f.image);
            ui.end_row();
            ui.label("or Dockerfile");
            ui.text_edit_singleline(&mut f.dockerfile);
            ui.end_row();
            ui.label("Size");
            ui.text_edit_singleline(&mut f.size);
            ui.end_row();
            ui.label("Labels");
            ui.text_edit_singleline(&mut f.labels);
            ui.end_row();
        });
        ui.label("Image or Dockerfile: fill in one. Labels are comma-separated owner/name.");
        let id = f.repo.trim().to_string();
        if ui.button("Add").clicked() {
            if let Some(cmd) = self.model.add_command() {
                self.adding = Some(id);
                self.send(cmd);
            }
        }
    }

    fn repo_list(&mut self, ui: &mut egui::Ui) {
        ui.heading("Repositories");
        if self.model.rows.is_empty() {
            ui.label("No repositories yet.");
        }
        let mut cmds = Vec::new();
        // Taken out so the token field can use the rest of the model while rows are drawn.
        let rows = std::mem::take(&mut self.model.rows);
        for row in &rows {
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.strong(&row.id);
                    let mut on = row.enabled;
                    if ui.checkbox(&mut on, "enabled").changed() {
                        cmds.push(Command::SetEnabled(row.id.clone(), on));
                    }
                    if ui.button("Edit").clicked() {
                        self.edit = Some((row.id.clone(), edit_form_of(row)));
                    }
                    if ui.button("Remove").clicked() {
                        cmds.push(Command::Remove(row.id.clone()));
                    }
                });
                if row.public {
                    ui.colored_label(
                        egui::Color32::from_rgb(220, 140, 0),
                        "PUBLIC repository: untrusted code can run on your runners",
                    );
                }
                let source = match &row.source {
                    Source::Image(i) => format!("image {i}"),
                    Source::Dockerfile(d) => format!("Dockerfile {d}"),
                };
                ui.label(format!(
                    "{} | size {} | labels {} | state {} | slots {}",
                    source,
                    row.size,
                    row.labels.join(", "),
                    row.state,
                    row.slots_text()
                ));
                ui.label(format!("Token: {}", row.token.text()));
                if let Some(e) = &row.last_error {
                    ui.colored_label(egui::Color32::LIGHT_RED, format!("Last error: {e}"));
                }
                if let Some((id, form)) = self.edit.as_mut().filter(|e| e.0 == row.id) {
                    egui::Grid::new(format!("edit {id}"))
                        .num_columns(2)
                        .show(ui, |ui| {
                            ui.label("Repository");
                            ui.label(id.as_str());
                            ui.end_row();
                            ui.label("Image");
                            ui.text_edit_singleline(&mut form.image);
                            ui.end_row();
                            ui.label("or Dockerfile");
                            ui.text_edit_singleline(&mut form.dockerfile);
                            ui.end_row();
                            ui.label("Size");
                            ui.text_edit_singleline(&mut form.size);
                            ui.end_row();
                            ui.label("Labels");
                            ui.text_edit_singleline(&mut form.labels);
                            ui.end_row();
                        });
                    ui.label("To change the repository, remove it and add it again.");
                    ui.label("Saving restarts the pool.");
                    let mut cancel = false;
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            let cmd = Command::Update {
                                id: id.clone(),
                                form: form.clone(),
                            };
                            match crate::gui_model::validate_add(&AddForm {
                                repo: id.clone(),
                                ..form.clone()
                            }) {
                                Ok(_) => cmds.push(cmd),
                                Err(e) => self.model.error = Some(e),
                            }
                        }
                        cancel = ui.button("Cancel").clicked();
                    });
                    if cancel {
                        self.edit = None;
                    }
                    return;
                }
                let open = self.token_for.as_deref() == Some(row.id.as_str());
                if !open {
                    if ui.button("Set token...").clicked() {
                        self.token_for = Some(row.id.clone());
                        wipe(&mut self.typed_token);
                    }
                    return;
                }
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.typed_token)
                            .password(true)
                            .hint_text("GitHub token"),
                    );
                    if ui.button("Save token").clicked() {
                        let mut buf = MaskedBuffer::default();
                        buf.set(&self.typed_token);
                        wipe(&mut self.typed_token);
                        self.model.token_input = buf;
                        cmds.extend(self.model.token_command(&row.id));
                        self.token_for = None;
                    }
                    if ui.button("Cancel").clicked() {
                        wipe(&mut self.typed_token);
                        self.token_for = None;
                    }
                });
            });
        }
        self.model.rows = rows;
        for c in cmds {
            self.send(c);
        }
    }

    /// A public repository was just added: keep it only if the user says so.
    fn public_dialog(&mut self, ctx: &egui::Context) {
        let Some((id, warning)) = self.public_question.clone() else {
            return;
        };
        egui::Window::new("Public repository")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(&warning);
                ui.label("Anyone can open a pull request there and run code on your machine.");
                ui.horizontal(|ui| {
                    if ui.button("Keep it").clicked() {
                        self.public_question = None;
                    }
                    if ui.button("Remove it").clicked() {
                        self.public_question = None;
                        self.send(Command::Remove(id.clone()));
                    }
                });
            });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.pump(ui.ctx());
        egui::CentralPanel::default().show(ui, |ui| {
            if self.connecting {
                ui.label("Connecting to the resident process...");
                return;
            }
            if self.model.resident_down() {
                ui.heading("The resident process is not running");
                ui.label("Start `runpool` (or log in again if it starts with the system); this window reconnects by itself.");
                return;
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                if let Some(e) = &self.model.error {
                    ui.colored_label(egui::Color32::LIGHT_RED, e);
                }
                for w in &self.model.warnings {
                    ui.colored_label(egui::Color32::from_rgb(220, 140, 0), w);
                }
                self.repo_list(ui);
                ui.separator();
                self.add_form(ui);
            });
        });
        self.public_dialog(ui.ctx());
    }
}
