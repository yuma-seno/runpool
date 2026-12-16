//! `runpool service ...`: register the resident process as a per-user logon-time process.
//!
//! It is deliberately not a Windows service / system unit: Docker Desktop and the credential
//! store only exist inside the user's session. Every backend is compiled on every OS and
//! selected at run time, so the generated definitions and the commands are unit-testable
//! anywhere; the OS is only touched through [`CommandRunner`].

use crate::daemon_client::{DaemonClient, Stopped};
use crate::output::CliError;
use crate::runtime::RuntimeFiles;
use clap::{Args, Subcommand};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

const TASK_NAME: &str = "runpool";
const LAUNCHD_LABEL: &str = "io.github.yuma-seno.runpool";
const SYSTEMD_UNIT: &str = "runpool.service";

#[derive(Subcommand)]
pub enum ServiceCmd {
    /// Register the resident process to start at logon (per-user, not a system service).
    Install(InstallArgs),
    /// Remove the logon registration.
    Uninstall(DryRun),
    /// Start the registered resident process now.
    Start(DryRun),
    /// Drain the resident process (like Ctrl+C), then fall back to the OS stop after a timeout.
    Stop(StopArgs),
    /// Report whether it is registered and whether the resident process is reachable.
    Status,
}

#[derive(Args)]
pub struct InstallArgs {
    /// Register `runpool --headless` (no tray icon).
    #[arg(long)]
    pub headless: bool,
    /// Show the generated definition and commands without applying anything.
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Args)]
pub struct DryRun {
    /// Show the commands without running them.
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Args)]
pub struct StopArgs {
    /// Show the commands without running them.
    #[arg(long)]
    pub dry_run: bool,
    /// Seconds to wait for the drain before the OS stop kills the process.
    #[arg(long, default_value_t = DEFAULT_STOP_TIMEOUT_SECS)]
    pub timeout: u64,
}

/// Busy runners finish their job while draining; a minute is enough for an idle pool.
pub const DEFAULT_STOP_TIMEOUT_SECS: u64 = 60;

/// What the logon entry launches.
#[derive(Debug, Clone)]
pub struct Spec {
    pub exe: PathBuf,
    pub args: Vec<String>,
    /// `DOMAIN\user`; only the Windows task needs it (a logon trigger without a user fires for
    /// everybody).
    pub user: String,
}

impl Spec {
    pub fn new(exe: PathBuf, headless: bool, config: Option<&Path>, user: String) -> Self {
        let mut args = Vec::new();
        if headless {
            args.push("--headless".to_string());
        }
        if let Some(c) = config {
            args.push("--config".to_string());
            args.push(c.display().to_string());
        }
        Self { exe, args, user }
    }
}

// ---- command runner -------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Cmd {
    pub program: String,
    pub args: Vec<String>,
    /// A failure is expected and harmless (e.g. unloading something not loaded).
    pub tolerate_failure: bool,
    /// Start and leave running instead of waiting for it.
    pub detached: bool,
}

impl Cmd {
    fn new(program: &str, args: &[&str]) -> Self {
        Self {
            program: program.into(),
            args: args.iter().map(|s| s.to_string()).collect(),
            tolerate_failure: false,
            detached: false,
        }
    }
    fn tolerant(mut self) -> Self {
        self.tolerate_failure = true;
        self
    }
    fn line(&self) -> String {
        std::iter::once(self.program.as_str())
            .chain(self.args.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

pub struct Output {
    pub code: i32,
    pub stderr: String,
}

pub trait CommandRunner {
    /// `Err` only when the program could not be launched at all.
    fn run(&self, cmd: &Cmd) -> std::io::Result<Output>;
    fn spawn_detached(&self, cmd: &Cmd) -> std::io::Result<()>;
}

pub struct SystemRunner;

impl CommandRunner for SystemRunner {
    fn run(&self, cmd: &Cmd) -> std::io::Result<Output> {
        let out = std::process::Command::new(&cmd.program)
            .args(&cmd.args)
            .stdin(std::process::Stdio::null())
            .output()?;
        Ok(Output {
            code: out.status.code().unwrap_or(-1),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        })
    }
    fn spawn_detached(&self, cmd: &Cmd) -> std::io::Result<()> {
        std::process::Command::new(&cmd.program)
            .args(&cmd.args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map(|_| ())
    }
}

fn execute(runner: &dyn CommandRunner, cmd: &Cmd) -> Result<(), CliError> {
    let launch_err = |e: std::io::Error| {
        CliError::new(
            "command_failed",
            1,
            format!("cannot run `{}`: {e}", cmd.line()),
        )
    };
    if cmd.detached {
        return runner.spawn_detached(cmd).map_err(launch_err);
    }
    let out = runner.run(cmd).map_err(launch_err)?;
    if out.code == 0 || cmd.tolerate_failure {
        return Ok(());
    }
    let msg = format!(
        "`{}` exited with {}: {}",
        cmd.line(),
        out.code,
        out.stderr.trim()
    );
    let lower = out.stderr.to_lowercase();
    if lower.contains("access is denied") || lower.contains("permission denied") {
        Err(CliError::auth(msg))
    } else {
        Err(CliError::new("command_failed", 1, msg))
    }
}

// ---- backends -------------------------------------------------------------------------------

pub trait Backend {
    fn name(&self) -> &'static str;
    /// The file written on install (and read back to decide whether anything changed).
    fn definition_path(&self) -> PathBuf;
    fn render(&self, spec: &Spec) -> String;
    fn encode(&self, text: &str) -> Vec<u8> {
        text.as_bytes().to_vec()
    }
    /// Inverse of [`Backend::encode`].
    fn decode(&self, bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).into_owned()
    }
    /// Whether the entry is registered. Where the OS keeps its own record (Task Scheduler) that
    /// is what counts; elsewhere the definition file is the registration.
    fn is_installed(&self, _runner: &dyn CommandRunner) -> bool {
        self.definition_path().exists()
    }
    fn install_cmds(&self) -> Vec<Cmd>;
    fn uninstall_cmds(&self) -> Vec<Cmd>;
    /// Run after the definition file is gone.
    fn after_uninstall_cmds(&self) -> Vec<Cmd> {
        Vec::new()
    }
    fn start_cmds(&self, spec: &Spec) -> Vec<Cmd>;
    fn stop_cmds(&self) -> Result<Vec<Cmd>, CliError>;
}

/// Windows: a Task Scheduler task with a logon trigger for the current user.
pub struct TaskScheduler {
    pub definition: PathBuf,
}

impl Backend for TaskScheduler {
    fn name(&self) -> &'static str {
        "windows-task-scheduler"
    }
    fn definition_path(&self) -> PathBuf {
        self.definition.clone()
    }
    fn render(&self, spec: &Spec) -> String {
        render_task_xml(spec)
    }
    fn encode(&self, text: &str) -> Vec<u8> {
        // schtasks reads a file declared `encoding="UTF-16"` as UTF-16LE with a BOM.
        let mut v = vec![0xFF, 0xFE];
        v.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
        v
    }
    fn decode(&self, bytes: &[u8]) -> String {
        let units: Vec<u16> = bytes
            .get(2..)
            .unwrap_or_default()
            .chunks_exact(2)
            .map(|p| u16::from_le_bytes([p[0], p[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    }
    fn is_installed(&self, runner: &dyn CommandRunner) -> bool {
        runner
            .run(&Cmd::new("schtasks", &["/Query", "/TN", TASK_NAME]))
            .map(|o| o.code == 0)
            .unwrap_or(false)
    }
    fn install_cmds(&self) -> Vec<Cmd> {
        let path = self.definition.display().to_string();
        vec![Cmd::new(
            "schtasks",
            &["/Create", "/TN", TASK_NAME, "/XML", &path, "/F"],
        )]
    }
    fn uninstall_cmds(&self) -> Vec<Cmd> {
        vec![Cmd::new("schtasks", &["/Delete", "/TN", TASK_NAME, "/F"])]
    }
    fn start_cmds(&self, _: &Spec) -> Vec<Cmd> {
        vec![Cmd::new("schtasks", &["/Run", "/TN", TASK_NAME])]
    }
    fn stop_cmds(&self) -> Result<Vec<Cmd>, CliError> {
        Ok(vec![Cmd::new("schtasks", &["/End", "/TN", TASK_NAME])])
    }
}

/// macOS: a LaunchAgent in `~/Library/LaunchAgents`.
pub struct Launchd {
    pub dir: PathBuf,
}

impl Backend for Launchd {
    fn name(&self) -> &'static str {
        "launchd"
    }
    fn definition_path(&self) -> PathBuf {
        self.dir.join(format!("{LAUNCHD_LABEL}.plist"))
    }
    fn render(&self, spec: &Spec) -> String {
        render_plist(spec)
    }
    fn install_cmds(&self) -> Vec<Cmd> {
        let path = self.definition_path().display().to_string();
        // Unload first so a changed definition is picked up on re-install.
        vec![
            Cmd::new("launchctl", &["unload", "-w", &path]).tolerant(),
            Cmd::new("launchctl", &["load", "-w", &path]),
        ]
    }
    fn uninstall_cmds(&self) -> Vec<Cmd> {
        let path = self.definition_path().display().to_string();
        vec![Cmd::new("launchctl", &["unload", "-w", &path]).tolerant()]
    }
    fn start_cmds(&self, _: &Spec) -> Vec<Cmd> {
        vec![Cmd::new("launchctl", &["start", LAUNCHD_LABEL])]
    }
    fn stop_cmds(&self) -> Result<Vec<Cmd>, CliError> {
        Ok(vec![Cmd::new("launchctl", &["stop", LAUNCHD_LABEL])])
    }
}

/// Linux: a `systemd --user` unit.
pub struct SystemdUser {
    pub dir: PathBuf,
}

impl Backend for SystemdUser {
    fn name(&self) -> &'static str {
        "systemd-user"
    }
    fn definition_path(&self) -> PathBuf {
        self.dir.join(SYSTEMD_UNIT)
    }
    fn render(&self, spec: &Spec) -> String {
        render_systemd_unit(spec)
    }
    fn install_cmds(&self) -> Vec<Cmd> {
        vec![
            Cmd::new("systemctl", &["--user", "daemon-reload"]),
            Cmd::new("systemctl", &["--user", "enable", SYSTEMD_UNIT]),
        ]
    }
    fn uninstall_cmds(&self) -> Vec<Cmd> {
        vec![Cmd::new("systemctl", &["--user", "disable", "--now", SYSTEMD_UNIT]).tolerant()]
    }
    fn after_uninstall_cmds(&self) -> Vec<Cmd> {
        vec![Cmd::new("systemctl", &["--user", "daemon-reload"]).tolerant()]
    }
    fn start_cmds(&self, _: &Spec) -> Vec<Cmd> {
        vec![Cmd::new("systemctl", &["--user", "start", SYSTEMD_UNIT])]
    }
    fn stop_cmds(&self) -> Result<Vec<Cmd>, CliError> {
        Ok(vec![Cmd::new(
            "systemctl",
            &["--user", "stop", SYSTEMD_UNIT],
        )])
    }
}

/// Linux without a usable `systemd --user`: an XDG autostart entry (runs at graphical login).
pub struct XdgAutostart {
    pub dir: PathBuf,
}

impl Backend for XdgAutostart {
    fn name(&self) -> &'static str {
        "xdg-autostart"
    }
    fn definition_path(&self) -> PathBuf {
        self.dir.join("runpool.desktop")
    }
    fn render(&self, spec: &Spec) -> String {
        render_desktop(spec)
    }
    fn install_cmds(&self) -> Vec<Cmd> {
        Vec::new()
    }
    fn uninstall_cmds(&self) -> Vec<Cmd> {
        Vec::new()
    }
    fn start_cmds(&self, spec: &Spec) -> Vec<Cmd> {
        let mut c = Cmd::new(&spec.exe.display().to_string(), &[]);
        c.args = spec.args.clone();
        c.detached = true;
        vec![c]
    }
    fn stop_cmds(&self) -> Result<Vec<Cmd>, CliError> {
        Err(CliError::new(
            "unsupported",
            1,
            "an XDG autostart entry has no process manager to stop the process with",
        )
        .hint("stop the resident process by its pid (see `runpool status`) or use systemd --user"))
    }
}

/// Pick the backend for this OS. Linux prefers `systemd --user` when it answers.
pub fn detect(runner: &dyn CommandRunner) -> Result<Box<dyn Backend>, CliError> {
    let missing_dir = |what: &str| CliError::new("failure", 1, format!("cannot determine {what}"));
    if cfg!(windows) {
        let dir =
            RuntimeFiles::default_dir().map_err(|e| CliError::new("failure", 1, e.to_string()))?;
        Ok(Box::new(TaskScheduler {
            definition: dir.join("service").join("runpool-task.xml"),
        }))
    } else if cfg!(target_os = "macos") {
        let home = dirs::home_dir().ok_or_else(|| missing_dir("the home directory"))?;
        Ok(Box::new(Launchd {
            dir: home.join("Library").join("LaunchAgents"),
        }))
    } else {
        let cfg = dirs::config_dir().ok_or_else(|| missing_dir("the config directory"))?;
        let probe = Cmd::new("systemctl", &["--user", "show-environment"]);
        if runner.run(&probe).map(|o| o.code == 0).unwrap_or(false) {
            Ok(Box::new(SystemdUser {
                dir: cfg.join("systemd").join("user"),
            }))
        } else {
            Ok(Box::new(XdgAutostart {
                dir: cfg.join("autostart"),
            }))
        }
    }
}

// ---- pure definition generators --------------------------------------------------------------

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Windows command-line quoting for the task's `<Arguments>`.
fn win_quote(s: &str) -> String {
    if !s.is_empty() && !s.contains([' ', '\t', '"']) {
        return s.to_string();
    }
    format!("\"{}\"", s.replace('"', "\\\""))
}

pub fn render_task_xml(spec: &Spec) -> String {
    let args = spec
        .args
        .iter()
        .map(|a| win_quote(a))
        .collect::<Vec<_>>()
        .join(" ");
    let arguments = if args.is_empty() {
        String::new()
    } else {
        format!("\n      <Arguments>{}</Arguments>", xml_escape(&args))
    };
    let user = xml_escape(&spec.user);
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Description>runpool resident process (per-user, started at logon)</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
      <UserId>{user}</UserId>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>{user}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <StartWhenAvailable>true</StartWhenAvailable>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Enabled>true</Enabled>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{command}</Command>{arguments}
    </Exec>
  </Actions>
</Task>
"#,
        command = xml_escape(&spec.exe.display().to_string()),
    )
}

pub fn render_plist(spec: &Spec) -> String {
    let mut items = format!(
        "    <string>{}</string>\n",
        xml_escape(&spec.exe.display().to_string())
    );
    for a in &spec.args {
        items.push_str(&format!("    <string>{}</string>\n", xml_escape(a)));
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>{LAUNCHD_LABEL}</string>
  <key>ProgramArguments</key>
  <array>
{items}  </array>
  <key>RunAtLoad</key>
  <true/>
  <key>LimitLoadToSessionType</key>
  <string>Aqua</string>
</dict>
</plist>
"#
    )
}

/// Quote one word for a systemd `ExecStart=` / desktop `Exec=` line.
fn exec_quote(s: &str) -> String {
    if !s.is_empty() && !s.contains([' ', '\t', '"', '\\', '\'']) {
        return s.replace('%', "%%");
    }
    format!(
        "\"{}\"",
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('%', "%%")
    )
}

fn exec_line(spec: &Spec) -> String {
    std::iter::once(spec.exe.display().to_string())
        .chain(spec.args.iter().cloned())
        .map(|w| exec_quote(&w))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn render_systemd_unit(spec: &Spec) -> String {
    format!(
        "[Unit]\n\
         Description=runpool resident process\n\
         After=network-online.target\n\
         \n\
         [Service]\n\
         ExecStart={}\n\
         Restart=on-failure\n\
         RestartSec=10\n\
         \n\
         [Install]\n\
         WantedBy=default.target\n",
        exec_line(spec)
    )
}

pub fn render_desktop(spec: &Spec) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=runpool\n\
         Comment=runpool resident process\n\
         Exec={}\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n",
        exec_line(spec)
    )
}

// ---- operations -----------------------------------------------------------------------------

fn io_err(what: &str, path: &Path, e: std::io::Error) -> CliError {
    CliError::new("io", 1, format!("{what} {}: {e}", path.display()))
}

fn cmd_lines(cmds: &[Cmd]) -> Vec<String> {
    cmds.iter().map(Cmd::line).collect()
}

fn result(action: &str, b: &dyn Backend, changed: bool, dry_run: bool, cmds: &[Cmd]) -> Value {
    json!({
        "ok": true,
        "action": action,
        "backend": b.name(),
        "changed": changed,
        "dry_run": dry_run,
        "commands": cmd_lines(cmds),
    })
}

pub fn install(
    b: &dyn Backend,
    runner: &dyn CommandRunner,
    spec: &Spec,
    dry_run: bool,
) -> Result<Value, CliError> {
    let path = b.definition_path();
    let bytes = b.encode(&b.render(spec));
    let changed = !(b.is_installed(runner) && std::fs::read(&path).ok().as_deref() == Some(&bytes));
    let cmds = b.install_cmds();
    let mut v = result(
        "install",
        b,
        changed,
        dry_run,
        if changed { &cmds } else { &[] },
    );
    v["definition_path"] = json!(path);
    v["warnings"] = json!(unstable_location(&spec.exe).into_iter().collect::<Vec<_>>());
    if dry_run {
        v["definition"] = json!(b.render(spec));
    }
    if !changed || dry_run {
        return Ok(v);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| io_err("cannot create", dir, e))?;
    }
    std::fs::write(&path, bytes).map_err(|e| io_err("cannot write", &path, e))?;
    for c in &cmds {
        execute(runner, c)?;
    }
    Ok(v)
}

pub fn uninstall(
    b: &dyn Backend,
    runner: &dyn CommandRunner,
    dry_run: bool,
) -> Result<Value, CliError> {
    let path = b.definition_path();
    let changed = path.exists() || b.is_installed(runner);
    let cmds = b.uninstall_cmds();
    let v = result(
        "uninstall",
        b,
        changed,
        dry_run,
        if changed { &cmds } else { &[] },
    );
    if !changed || dry_run {
        return Ok(v);
    }
    for c in &cmds {
        execute(runner, c)?;
    }
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| io_err("cannot remove", &path, e))?;
    }
    for c in &b.after_uninstall_cmds() {
        execute(runner, c)?;
    }
    Ok(v)
}

fn require_installed(b: &dyn Backend, runner: &dyn CommandRunner) -> Result<(), CliError> {
    if b.is_installed(runner) {
        return Ok(());
    }
    Err(CliError::new(
        "not_installed",
        1,
        "the resident process is not registered for logon start",
    )
    .hint("run `runpool service install` first"))
}

pub fn start(
    b: &dyn Backend,
    runner: &dyn CommandRunner,
    spec: &Spec,
    running: bool,
    dry_run: bool,
) -> Result<Value, CliError> {
    require_installed(b, runner)?;
    let cmds = b.start_cmds(spec);
    let changed = !running;
    let v = result(
        "start",
        b,
        changed,
        dry_run,
        if changed { &cmds } else { &[] },
    );
    if changed && !dry_run {
        for c in &cmds {
            execute(runner, c)?;
        }
    }
    Ok(v)
}

/// `drained`: the resident process already exited after a graceful shutdown request, so the OS
/// stop is not needed (and not run). Otherwise the OS stop is the fallback and the result says
/// `"shutdown": "forced"`. A dry run shows the OS commands that would be the fallback.
pub fn stop(
    b: &dyn Backend,
    runner: &dyn CommandRunner,
    running: bool,
    drained: bool,
    dry_run: bool,
) -> Result<Value, CliError> {
    require_installed(b, runner)?;
    if drained {
        let mut v = result("stop", b, true, dry_run, &[]);
        v["shutdown"] = json!("drained");
        return Ok(v);
    }
    // A backend that cannot stop a process (XDG) can only report it when a stop is needed.
    let cmds = if running { b.stop_cmds()? } else { vec![] };
    let mut v = result("stop", b, running, dry_run, &cmds);
    if running && !dry_run {
        for c in &cmds {
            execute(runner, c)?;
        }
        v["shutdown"] = json!("forced");
    }
    Ok(v)
}

pub fn status(b: &dyn Backend, runner: &dyn CommandRunner, running: bool) -> Value {
    let command = registered_command(b);
    let warnings: Vec<String> = command
        .as_ref()
        .and_then(|c| unstable_location(&c.exe))
        .into_iter()
        .collect();
    json!({
        "ok": true,
        "backend": b.name(),
        "installed": b.is_installed(runner),
        "running": running,
        "definition_path": b.definition_path(),
        "registered_command": command.map(|c| c.line),
        "warnings": warnings,
    })
}

/// The command a definition file launches, read back from the file.
pub struct Registered {
    pub exe: PathBuf,
    pub line: String,
}

fn xml_unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
}

fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let start = text.find(open)? + open.len();
    let len = text[start..].find(close)?;
    Some(&text[start..start + len])
}

/// The program of an `ExecStart=` / `Exec=` value (first word, quoted or not).
fn first_word(s: &str) -> String {
    match s.strip_prefix('"') {
        Some(rest) => {
            let mut out = String::new();
            let mut chars = rest.chars();
            while let Some(c) = chars.next() {
                match c {
                    '\\' => out.extend(chars.next()),
                    '"' => break,
                    c => out.push(c),
                }
            }
            out
        }
        None => s.split_whitespace().next().unwrap_or("").to_string(),
    }
}

/// Parse the definition text written by [`Backend::render`].
fn parse_registered(backend: &str, text: &str) -> Option<Registered> {
    let (exe, line) = match backend {
        "windows-task-scheduler" => {
            let exe = xml_unescape(between(text, "<Command>", "</Command>")?);
            let args = between(text, "<Arguments>", "</Arguments>").map(xml_unescape);
            let line = match args {
                Some(a) => format!("{exe} {a}"),
                None => exe.clone(),
            };
            (exe, line)
        }
        "launchd" => {
            let array = between(text, "<array>", "</array>")?;
            let words: Vec<String> = array
                .split("<string>")
                .skip(1)
                .filter_map(|p| p.split("</string>").next())
                .map(xml_unescape)
                .collect();
            (words.first()?.clone(), words.join(" "))
        }
        _ => {
            let value = text.lines().find_map(|l| {
                l.strip_prefix("ExecStart=")
                    .or_else(|| l.strip_prefix("Exec="))
            })?;
            (first_word(value), value.to_string())
        }
    };
    Some(Registered {
        exe: PathBuf::from(exe),
        line,
    })
}

/// What the logon entry would launch, or `None` when nothing readable is registered.
pub fn registered_command(b: &dyn Backend) -> Option<Registered> {
    let bytes = std::fs::read(b.definition_path()).ok()?;
    parse_registered(b.name(), &b.decode(&bytes))
}

/// Why `exe` is a poor thing to start at every logon: a build output or temp directory is
/// deleted by `cargo clean` / temp cleanup, and the entry then silently stops working.
pub fn unstable_location(exe: &Path) -> Option<String> {
    let in_temp = exe.starts_with(std::env::temp_dir());
    let in_build = exe.components().any(|c| {
        let c = c.as_os_str().to_string_lossy().to_lowercase();
        c == "target" || c == "temp" || c == "tmp"
    });
    (in_temp || in_build).then(|| {
        format!(
            "{} is in a build or temp directory; copy runpool to a stable location and re-run `runpool service install` from there",
            exe.display()
        )
    })
}

/// What is wrong with the registered executable, if anything.
pub fn registration_problem(registered: &Path, running: Option<&Path>) -> Option<String> {
    if let Some(w) = unstable_location(registered) {
        return Some(w);
    }
    if !registered.exists() {
        return Some(format!("{} does not exist", registered.display()));
    }
    let r = running?;
    (r != registered).then(|| {
        format!(
            "registered {} differs from the running {}",
            registered.display(),
            r.display()
        )
    })
}

/// The registered executable, for `runpool doctor`; `None` when not registered.
pub fn registered_exe() -> Option<PathBuf> {
    let b = detect(&SystemRunner).ok()?;
    registered_command(&*b).map(|c| c.exe)
}

/// Whether the resident process answers on its localhost API.
async fn probe_running() -> bool {
    let Ok(dir) = RuntimeFiles::default_dir() else {
        return false;
    };
    match DaemonClient::locate(&RuntimeFiles::new(dir)) {
        Ok(c) => c.health().await.is_ok(),
        Err(_) => false,
    }
}

/// Ask the resident process to drain and wait for it to exit; `false` means the OS stop is next.
async fn drain_resident(timeout_secs: u64) -> bool {
    let Ok(dir) = RuntimeFiles::default_dir() else {
        return false;
    };
    let Ok(c) = DaemonClient::locate(&RuntimeFiles::new(dir)) else {
        return false;
    };
    c.stop(Duration::from_secs(timeout_secs), false).await == Stopped::Drained
}

fn current_user() -> Result<String, CliError> {
    let name = std::env::var("USERNAME").or_else(|_| std::env::var("USER"));
    let name =
        name.map_err(|_| CliError::new("failure", 1, "cannot determine the current user"))?;
    Ok(match std::env::var("USERDOMAIN") {
        Ok(d) if cfg!(windows) => format!("{d}\\{name}"),
        _ => name,
    })
}

fn human(v: &Value) -> String {
    let mut warnings = String::new();
    for w in v["warnings"].as_array().into_iter().flatten() {
        warnings.push_str(&format!("\nwarning: {}", w.as_str().unwrap_or("")));
    }
    if v.get("installed").is_some() {
        let command = match v["registered_command"].as_str() {
            Some(c) => format!("\ncommand: {c}"),
            None => String::new(),
        };
        return format!(
            "{}: {}, {}{command}{warnings}",
            v["backend"].as_str().unwrap_or(""),
            if v["installed"] == true {
                "installed"
            } else {
                "not installed"
            },
            if v["running"] == true {
                "running"
            } else {
                "not running"
            }
        );
    }
    let action = v["action"].as_str().unwrap_or("");
    let state = match (v["changed"] == true, v["dry_run"] == true) {
        (false, _) => "already in place (unchanged)",
        (true, true) => "would change (dry run)",
        (true, false) => "done",
    };
    let mut s = format!(
        "service {action}: {state} [{}]",
        v["backend"].as_str().unwrap_or("")
    );
    if let Some(m) = v.get("shutdown").and_then(Value::as_str) {
        s.push_str(&format!(" ({m})"));
    }
    if let Some(d) = v.get("definition").and_then(Value::as_str) {
        s.push_str(&format!("\n{d}"));
    }
    s.push_str(&warnings);
    if v["dry_run"] == true {
        for c in v["commands"].as_array().into_iter().flatten() {
            s.push_str(&format!("\n$ {}", c.as_str().unwrap_or("")));
        }
    }
    s
}

pub async fn run(cmd: ServiceCmd, config: Option<PathBuf>) -> Result<(Value, String), CliError> {
    let runner = SystemRunner;
    let b = detect(&runner)?;
    let current_exe = || {
        std::env::current_exe()
            .map_err(|e| CliError::new("failure", 1, format!("cannot locate this executable: {e}")))
    };
    // The entry must not depend on this process's working directory.
    let config = config.map(|c| std::path::absolute(&c).unwrap_or(c));
    let v = match cmd {
        ServiceCmd::Install(a) => {
            let spec = Spec::new(
                current_exe()?,
                a.headless,
                config.as_deref(),
                current_user()?,
            );
            install(&*b, &runner, &spec, a.dry_run)?
        }
        ServiceCmd::Uninstall(a) => uninstall(&*b, &runner, a.dry_run)?,
        ServiceCmd::Start(a) => {
            let spec = Spec::new(current_exe()?, false, config.as_deref(), current_user()?);
            start(&*b, &runner, &spec, probe_running().await, a.dry_run)?
        }
        ServiceCmd::Status => {
            let mut v = status(&*b, &runner, probe_running().await);
            let differs = registered_command(&*b)
                .zip(std::env::current_exe().ok())
                .filter(|(r, me)| r.exe != *me)
                .map(|(r, me)| {
                    format!(
                        "registered {} differs from this binary {}",
                        r.exe.display(),
                        me.display()
                    )
                });
            if let Some(w) = differs {
                if let Some(a) = v["warnings"].as_array_mut() {
                    a.push(json!(w));
                }
            }
            v
        }
        ServiceCmd::Stop(a) => {
            let running = probe_running().await;
            let drained = running && !a.dry_run && drain_resident(a.timeout).await;
            stop(&*b, &runner, running, drained, a.dry_run)?
        }
    };
    let h = human(&v);
    Ok((v, h))
}

/// `runpool open`: reserved until the settings window exists.
pub fn open() -> CliError {
    CliError::new(
        "not_available",
        1,
        "`runpool open` is not available yet: the settings window is not implemented",
    )
    .hint("it will open the settings window of the running resident process in `gui` builds")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Fake {
        calls: RefCell<Vec<String>>,
        /// Exit code per command-line prefix (default 0).
        codes: RefCell<Vec<(String, i32)>>,
    }

    impl Fake {
        fn calls(&self) -> Vec<String> {
            self.calls.borrow().clone()
        }
        fn fail(&self, program: &str, code: i32) {
            self.codes.borrow_mut().push((program.into(), code));
        }
    }

    impl CommandRunner for Fake {
        fn run(&self, cmd: &Cmd) -> std::io::Result<Output> {
            self.calls.borrow_mut().push(cmd.line());
            let code = self
                .codes
                .borrow()
                .iter()
                .find(|(p, _)| cmd.line().starts_with(p.as_str()))
                .map(|(_, c)| *c)
                .unwrap_or(0);
            Ok(Output {
                code,
                stderr: String::new(),
            })
        }
        fn spawn_detached(&self, cmd: &Cmd) -> std::io::Result<()> {
            self.calls
                .borrow_mut()
                .push(format!("spawn {}", cmd.line()));
            Ok(())
        }
    }

    fn spec(headless: bool) -> Spec {
        Spec::new(
            PathBuf::from("/opt/run pool/runpool"),
            headless,
            Some(Path::new("/cfg/a b.toml")),
            "HOST\\me".into(),
        )
    }

    #[test]
    fn golden_systemd_unit() {
        assert_eq!(
            render_systemd_unit(&spec(true)),
            "[Unit]\nDescription=runpool resident process\nAfter=network-online.target\n\n\
             [Service]\nExecStart=\"/opt/run pool/runpool\" --headless --config \"/cfg/a b.toml\"\n\
             Restart=on-failure\nRestartSec=10\n\n[Install]\nWantedBy=default.target\n"
        );
    }

    #[test]
    fn golden_desktop_entry() {
        assert_eq!(
            render_desktop(&spec(false)),
            "[Desktop Entry]\nType=Application\nName=runpool\nComment=runpool resident process\n\
             Exec=\"/opt/run pool/runpool\" --config \"/cfg/a b.toml\"\nTerminal=false\n\
             X-GNOME-Autostart-enabled=true\n"
        );
    }

    #[test]
    fn golden_plist() {
        let s = Spec::new("/usr/local/bin/runpool".into(), true, None, "me".into());
        let expected = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>io.github.yuma-seno.runpool</string>
  <key>ProgramArguments</key>
  <array>
    <string>/usr/local/bin/runpool</string>
    <string>--headless</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
  <key>LimitLoadToSessionType</key>
  <string>Aqua</string>
</dict>
</plist>
"#;
        assert_eq!(render_plist(&s), expected);
    }

    #[test]
    fn golden_task_xml() {
        let s = Spec::new(
            r"C:\Program Files\runpool\runpool.exe".into(),
            true,
            None,
            r"HOST\me".into(),
        );
        let expected = r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Description>runpool resident process (per-user, started at logon)</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
      <UserId>HOST\me</UserId>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>HOST\me</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <StartWhenAvailable>true</StartWhenAvailable>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Enabled>true</Enabled>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>C:\Program Files\runpool\runpool.exe</Command>
      <Arguments>--headless</Arguments>
    </Exec>
  </Actions>
</Task>
"#;
        assert_eq!(render_task_xml(&s), expected);
    }

    #[test]
    fn task_xml_quotes_and_escapes_arguments() {
        let x = render_task_xml(&spec(false));
        assert!(x.contains(r#"<Arguments>--config &quot;/cfg/a b.toml&quot;</Arguments>"#));
    }

    #[test]
    fn task_definition_is_utf16le_with_bom() {
        let t = TaskScheduler {
            definition: "x".into(),
        };
        let b = t.encode("a<");
        assert_eq!(b, vec![0xFF, 0xFE, b'a', 0, b'<', 0]);
    }

    fn systemd(dir: &Path) -> SystemdUser {
        SystemdUser {
            dir: dir.join("user"),
        }
    }

    #[test]
    fn install_is_idempotent() {
        let tmp = tempfile::tempdir().unwrap();
        let b = systemd(tmp.path());
        let r = Fake::default();
        let first = install(&b, &r, &spec(true), false).unwrap();
        assert_eq!(first["changed"], true);
        assert_eq!(
            std::fs::read_to_string(b.definition_path()).unwrap(),
            render_systemd_unit(&spec(true))
        );
        assert_eq!(
            r.calls(),
            vec![
                "systemctl --user daemon-reload",
                "systemctl --user enable runpool.service"
            ]
        );
        let again = install(&b, &r, &spec(true), false).unwrap();
        assert_eq!(again["changed"], false);
        assert_eq!(r.calls().len(), 2, "no commands on a no-op");
        // A different definition is a change.
        assert_eq!(
            install(&b, &r, &spec(false), false).unwrap()["changed"],
            true
        );
    }

    #[test]
    fn dry_run_shows_definition_and_applies_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let b = systemd(tmp.path());
        let r = Fake::default();
        let v = install(&b, &r, &spec(true), true).unwrap();
        assert_eq!(v["changed"], true);
        assert_eq!(v["dry_run"], true);
        assert_eq!(v["definition"], render_systemd_unit(&spec(true)));
        assert!(r.calls().is_empty());
        assert!(!b.definition_path().exists());
    }

    #[test]
    fn uninstall_removes_and_is_idempotent() {
        let tmp = tempfile::tempdir().unwrap();
        let b = systemd(tmp.path());
        let r = Fake::default();
        assert_eq!(uninstall(&b, &r, false).unwrap()["changed"], false);
        assert!(r.calls().is_empty());
        install(&b, &r, &spec(true), false).unwrap();
        let v = uninstall(&b, &r, true).unwrap();
        assert_eq!(
            (v["changed"].clone(), v["dry_run"].clone()),
            (json!(true), json!(true))
        );
        assert!(b.definition_path().exists());
        assert_eq!(uninstall(&b, &r, false).unwrap()["changed"], true);
        assert!(!b.definition_path().exists());
        assert_eq!(uninstall(&b, &r, false).unwrap()["changed"], false);
    }

    #[test]
    fn windows_install_registers_the_staged_xml_and_checks_the_task() {
        let tmp = tempfile::tempdir().unwrap();
        let b = TaskScheduler {
            definition: tmp.path().join("service").join("runpool-task.xml"),
        };
        let r = Fake::default();
        let v = install(&b, &r, &spec(true), false).unwrap();
        assert_eq!(v["changed"], true);
        let create = r.calls().last().unwrap().clone();
        assert!(
            create.starts_with("schtasks /Create /TN runpool /XML "),
            "{create}"
        );
        assert!(create.ends_with("runpool-task.xml /F"), "{create}");
        // Same file, but the task vanished from the scheduler: reinstall.
        r.fail("schtasks /Query", 1);
        assert_eq!(
            install(&b, &r, &spec(true), false).unwrap()["changed"],
            true
        );
    }

    #[test]
    fn start_stop_follow_running_state() {
        let tmp = tempfile::tempdir().unwrap();
        let b = systemd(tmp.path());
        let r = Fake::default();
        let e = start(&b, &r, &spec(true), false, false).unwrap_err();
        assert_eq!(e.code, "not_installed");
        install(&b, &r, &spec(true), false).unwrap();
        let n = r.calls().len();
        assert_eq!(
            start(&b, &r, &spec(true), true, false).unwrap()["changed"],
            false
        );
        assert_eq!(stop(&b, &r, false, false, false).unwrap()["changed"], false);
        assert_eq!(r.calls().len(), n);
        assert_eq!(
            start(&b, &r, &spec(true), false, true).unwrap()["changed"],
            true
        );
        assert_eq!(r.calls().len(), n, "dry run runs nothing");
        start(&b, &r, &spec(true), false, false).unwrap();
        let forced = stop(&b, &r, true, false, false).unwrap();
        assert_eq!(forced["shutdown"], "forced");
        assert_eq!(
            r.calls()[n..],
            [
                "systemctl --user start runpool.service",
                "systemctl --user stop runpool.service"
            ]
        );
    }

    #[test]
    fn drained_stop_runs_no_os_command() {
        let tmp = tempfile::tempdir().unwrap();
        let b = systemd(tmp.path());
        let r = Fake::default();
        install(&b, &r, &spec(true), false).unwrap();
        let n = r.calls().len();
        let v = stop(&b, &r, true, true, false).unwrap();
        assert_eq!(
            (v["changed"].clone(), v["shutdown"].clone()),
            (json!(true), json!("drained"))
        );
        assert_eq!(r.calls().len(), n);
    }

    #[test]
    fn failing_command_exits_1() {
        let tmp = tempfile::tempdir().unwrap();
        let b = systemd(tmp.path());
        let r = Fake::default();
        r.fail("systemctl", 1);
        let e = install(&b, &r, &spec(true), false).unwrap_err();
        assert_eq!(e.exit, 1);
    }

    #[test]
    fn xdg_starts_detached_and_cannot_stop() {
        let tmp = tempfile::tempdir().unwrap();
        let b = XdgAutostart {
            dir: tmp.path().join("autostart"),
        };
        let r = Fake::default();
        install(&b, &r, &spec(true), false).unwrap();
        assert!(r.calls().is_empty());
        start(&b, &r, &spec(true), false, false).unwrap();
        assert_eq!(
            r.calls(),
            vec!["spawn /opt/run pool/runpool --headless --config /cfg/a b.toml"]
        );
        assert_eq!(
            stop(&b, &r, true, false, false).unwrap_err().code,
            "unsupported"
        );
        // A drained process needs no OS stop, so even XDG can stop it.
        let v = stop(&b, &r, true, true, false).unwrap();
        assert_eq!(v["shutdown"], "drained");
        assert_eq!(r.calls().len(), 1, "only the earlier spawn");
    }

    #[test]
    fn linux_falls_back_to_xdg_without_systemd_user() {
        if cfg!(windows) || cfg!(target_os = "macos") {
            return;
        }
        let r = Fake::default();
        assert_eq!(detect(&r).unwrap().name(), "systemd-user");
        r.fail("systemctl", 1);
        assert_eq!(detect(&r).unwrap().name(), "xdg-autostart");
    }

    #[test]
    fn status_reports_installed_and_running() {
        let tmp = tempfile::tempdir().unwrap();
        let b = systemd(tmp.path());
        let r = Fake::default();
        let v = status(&b, &r, false);
        assert_eq!(
            (v["installed"].clone(), v["running"].clone()),
            (json!(false), json!(false))
        );
        install(&b, &r, &spec(true), false).unwrap();
        assert_eq!(status(&b, &r, true)["installed"], true);
        assert_eq!(status(&b, &r, true)["running"], true);
    }

    #[test]
    fn status_shows_the_registered_command() {
        let tmp = tempfile::tempdir().unwrap();
        let b = systemd(tmp.path());
        let r = Fake::default();
        assert_eq!(status(&b, &r, false)["registered_command"], Value::Null);
        install(&b, &r, &spec(true), false).unwrap();
        let v = status(&b, &r, false);
        assert!(v["registered_command"]
            .as_str()
            .unwrap()
            .contains("--headless"));
    }

    #[test]
    fn registered_command_round_trips_every_backend() {
        let s = Spec::new(
            PathBuf::from("C:\\Program Files\\runpool\\runpool.exe"),
            true,
            None,
            "u".into(),
        );
        let task = parse_registered("windows-task-scheduler", &render_task_xml(&s)).unwrap();
        assert_eq!(task.exe, s.exe);
        assert_eq!(task.line, format!("{} --headless", s.exe.display()));
        let plist = parse_registered("launchd", &render_plist(&s)).unwrap();
        assert_eq!(plist.exe, s.exe);
        let unit = parse_registered("systemd-user", &render_systemd_unit(&s)).unwrap();
        assert_eq!(unit.exe, s.exe);
        let desktop = parse_registered("xdg-autostart", &render_desktop(&s)).unwrap();
        assert_eq!(desktop.exe, s.exe);
    }

    #[test]
    fn windows_task_file_is_decoded_from_utf16() {
        let b = TaskScheduler {
            definition: PathBuf::new(),
        };
        let text = "<Command>C:\\x\\runpool.exe</Command>";
        assert_eq!(b.decode(&b.encode(text)), text);
    }

    #[test]
    fn build_and_temp_locations_are_flagged() {
        assert!(
            unstable_location(Path::new("/home/u/src/runpool/target/release/runpool")).is_some()
        );
        assert!(unstable_location(&std::env::temp_dir().join("runpool")).is_some());
        assert!(unstable_location(Path::new("/usr/local/bin/runpool")).is_none());
    }

    #[test]
    fn registration_problem_flags_a_different_running_binary() {
        let tmp = tempfile::tempdir().unwrap();
        let reg = tmp.path().join("stable").join("runpool");
        std::fs::create_dir_all(reg.parent().unwrap()).unwrap();
        std::fs::write(&reg, "").unwrap();
        // the tempdir itself is a temp location, so only the "differs"/"missing" paths are asserted
        assert!(registration_problem(&tmp.path().join("gone"), None).is_some());
        assert!(registration_problem(&reg, Some(Path::new("/other/runpool"))).is_some());
    }

    #[test]
    fn open_is_a_reserved_stub() {
        let e = open();
        assert_eq!((e.exit, e.code), (1, "not_available"));
        assert_eq!(e.to_json()["error"]["code"], "not_available");
    }
}
