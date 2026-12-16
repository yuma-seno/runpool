//! The tray's menu and icon as pure functions of the resident process's state. Nothing here
//! touches the operating system, so every rule is covered by unit tests.

/// What a repo's pool is doing, as far as the tray cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Running,
    Draining,
    Failed,
    /// Enabled but without a pool yet, or disabled.
    Idle,
}

impl Phase {
    pub fn from_state(state: &str) -> Self {
        match state {
            "running" => Phase::Running,
            "draining" => Phase::Draining,
            "failed" => Phase::Failed,
            _ => Phase::Idle,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoView {
    pub id: String,
    pub enabled: bool,
    pub phase: Phase,
    /// Runner slots that are retrying after a failure.
    pub failing_slots: usize,
    /// Configured slots (the pool size); 0 for a removed repo that is only draining.
    pub size: usize,
    /// Slots whose runner is registered and up.
    pub running: usize,
}

/// Everything the tray shows, taken from the daemon.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrayState {
    pub repos: Vec<RepoView>,
    /// "Pause all": pools are drained, the configuration is untouched.
    pub paused: bool,
    /// Quit was chosen (or a signal arrived): busy runners are finishing.
    pub quitting: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconState {
    /// Green.
    Running,
    /// Yellow: something is failing or draining.
    Degraded,
    /// Grey: paused, or nothing is enabled.
    Paused,
    /// Red: every enabled repo failed to start.
    Error,
}

pub fn icon_state(s: &TrayState) -> IconState {
    if s.quitting {
        return IconState::Degraded;
    }
    let enabled: Vec<&RepoView> = s.repos.iter().filter(|r| r.enabled).collect();
    if s.paused || enabled.is_empty() {
        return IconState::Paused;
    }
    let failed = enabled.iter().filter(|r| r.phase == Phase::Failed).count();
    if failed == enabled.len() {
        return IconState::Error;
    }
    let degraded = failed > 0
        || s.repos
            .iter()
            .any(|r| r.phase == Phase::Draining || r.failing_slots > 0);
    if degraded {
        IconState::Degraded
    } else {
        IconState::Running
    }
}

/// The first menu line, also used as the tooltip.
pub fn status_line(s: &TrayState) -> String {
    if s.quitting {
        return "Quitting: waiting for busy runners".into();
    }
    if s.paused {
        return "Paused".into();
    }
    let enabled = s.repos.iter().filter(|r| r.enabled).count();
    if s.repos.is_empty() {
        return "No repositories configured".into();
    }
    if enabled == 0 {
        return "All repositories disabled".into();
    }
    let count = |p: Phase| s.repos.iter().filter(|r| r.enabled && r.phase == p).count();
    let (up, size) = s
        .repos
        .iter()
        .filter(|r| r.enabled)
        .fold((0, 0), |(u, z), r| (u + r.running, z + r.size));
    let mut line = format!(
        "{} of {enabled} repos running \u{b7} {up} of {size} slots up",
        count(Phase::Running)
    );
    for (n, word) in [
        (count(Phase::Failed), "failed"),
        (count(Phase::Draining), "draining"),
    ] {
        if n > 0 {
            line.push_str(&format!(", {n} {word}"));
        }
    }
    line
}

/// One line of the menu. `id` is what comes back as the click event; see [`parse_id`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// Not clickable.
    Label(String),
    Separator,
    Check {
        id: String,
        text: String,
        checked: bool,
    },
    Button {
        id: String,
        text: String,
        enabled: bool,
    },
}

const PAUSE: &str = "pause";
const RESUME: &str = "resume";
const SETTINGS: &str = "settings";
const LOG: &str = "log";
const SETTINGS_FAILED: &str = "settings-failed";

/// The `__settings` window exists; `false` would show the menu item disabled and say so.
const SETTINGS_IMPLEMENTED: bool = true;
const QUIT: &str = "quit";
const REPO_ON: &str = "repo-on:";
const REPO_OFF: &str = "repo-off:";

/// What a click asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    SetEnabled { id: String, enabled: bool },
    Pause,
    Resume,
    OpenSettings,
    OpenLog,
    Quit,
}

pub fn parse_id(id: &str) -> Option<Action> {
    if let Some(repo) = id.strip_prefix(REPO_ON) {
        return Some(Action::SetEnabled {
            id: repo.into(),
            enabled: true,
        });
    }
    if let Some(repo) = id.strip_prefix(REPO_OFF) {
        return Some(Action::SetEnabled {
            id: repo.into(),
            enabled: false,
        });
    }
    match id {
        PAUSE => Some(Action::Pause),
        RESUME => Some(Action::Resume),
        SETTINGS => Some(Action::OpenSettings),
        LOG | SETTINGS_FAILED => Some(Action::OpenLog),
        QUIT => Some(Action::Quit),
        _ => None,
    }
}

fn settings_items(implemented: bool, open: bool, failed: bool) -> Vec<Item> {
    let (text, enabled) = if !implemented {
        ("Open settings (not implemented yet)", false)
    } else if open {
        ("Settings are open", false)
    } else {
        ("Open settings", true)
    };
    let mut items = vec![Item::Button {
        id: SETTINGS.into(),
        text: text.into(),
        enabled,
    }];
    if failed {
        items.push(Item::Button {
            id: SETTINGS_FAILED.into(),
            text: "Settings failed to start \u{2013} open log".into(),
            enabled: true,
        });
    }
    items
}

/// The whole menu. `settings_open`: the settings window (a child process) is running, so a
/// second one is not offered. `settings_failed`: starting it failed, so the log is offered.
pub fn menu(s: &TrayState, settings_open: bool, settings_failed: bool) -> Vec<Item> {
    let mut items = vec![Item::Label(status_line(s)), Item::Separator];
    for r in &s.repos {
        let suffix = match r.phase {
            Phase::Failed => " (failed)",
            Phase::Draining => " (draining)",
            _ => "",
        };
        let slots = if r.size > 0 {
            format!(" ({}/{} slots)", r.running, r.size)
        } else {
            String::new()
        };
        // The id carries the value a click sets, so the handler needs no view of the state.
        items.push(Item::Check {
            id: format!("{}{}", if r.enabled { REPO_OFF } else { REPO_ON }, r.id),
            text: format!("{}{slots}{suffix}", r.id),
            checked: r.enabled,
        });
    }
    if !s.repos.is_empty() {
        items.push(Item::Separator);
    }
    items.push(Item::Button {
        id: if s.paused { RESUME } else { PAUSE }.into(),
        text: if s.paused { "Resume all" } else { "Pause all" }.into(),
        enabled: !s.quitting,
    });
    items.extend(settings_items(
        SETTINGS_IMPLEMENTED,
        settings_open,
        settings_failed,
    ));
    items.push(Item::Button {
        id: LOG.into(),
        text: "Open log file".into(),
        enabled: true,
    });
    items.push(Item::Separator);
    items.push(Item::Button {
        id: QUIT.into(),
        text: "Quit".into(),
        enabled: !s.quitting,
    });
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(id: &str, enabled: bool, phase: Phase) -> RepoView {
        RepoView {
            id: id.into(),
            enabled,
            phase,
            failing_slots: 0,
            size: 4,
            running: if phase == Phase::Running { 4 } else { 0 },
        }
    }

    fn texts(s: &TrayState) -> Vec<String> {
        menu(s, false, false)
            .into_iter()
            .filter_map(|i| match i {
                Item::Check { text, .. } => Some(text),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn one_repo_shows_its_slots_in_item_and_status() {
        let s = state(vec![repo("a/b", true, Phase::Running)]);
        assert_eq!(
            status_line(&s),
            "1 of 1 repos running \u{b7} 4 of 4 slots up"
        );
        assert_eq!(texts(&s), vec!["a/b (4/4 slots)"]);
    }

    #[test]
    fn several_repos_sum_slots_of_enabled_repos_only() {
        let mut partial = repo("a/b", true, Phase::Running);
        partial.running = 3;
        let s = state(vec![
            partial,
            repo("a/c", true, Phase::Running),
            repo("a/d", false, Phase::Idle),
        ]);
        assert_eq!(
            status_line(&s),
            "2 of 2 repos running \u{b7} 7 of 8 slots up"
        );
        assert_eq!(
            texts(&s),
            vec!["a/b (3/4 slots)", "a/c (4/4 slots)", "a/d (0/4 slots)"]
        );
    }

    #[test]
    fn slot_counts_coexist_with_failed_and_draining_suffixes() {
        let s = state(vec![
            repo("a/b", true, Phase::Failed),
            repo("a/c", true, Phase::Draining),
        ]);
        assert_eq!(
            texts(&s),
            vec!["a/b (0/4 slots) (failed)", "a/c (0/4 slots) (draining)"]
        );
        assert_eq!(
            status_line(&s),
            "0 of 2 repos running \u{b7} 0 of 8 slots up, 1 failed, 1 draining"
        );
    }

    #[test]
    fn paused_and_disabled_states_keep_their_status_and_slot_text() {
        let mut s = state(vec![repo("a/b", true, Phase::Running)]);
        s.paused = true;
        assert_eq!(status_line(&s), "Paused");
        assert_eq!(texts(&s), vec!["a/b (4/4 slots)"]);
        let off = state(vec![repo("a/b", false, Phase::Idle)]);
        assert_eq!(status_line(&off), "All repositories disabled");
        assert_eq!(texts(&off), vec!["a/b (0/4 slots)"]);
    }

    fn state(repos: Vec<RepoView>) -> TrayState {
        TrayState {
            repos,
            ..Default::default()
        }
    }

    #[test]
    fn icon_is_green_when_every_enabled_repo_runs() {
        let s = state(vec![
            repo("a/b", true, Phase::Running),
            repo("a/c", false, Phase::Idle),
        ]);
        assert_eq!(icon_state(&s), IconState::Running);
    }

    #[test]
    fn icon_is_yellow_for_a_partial_failure_a_draining_pool_or_retrying_slots() {
        let partial = state(vec![
            repo("a/b", true, Phase::Running),
            repo("a/c", true, Phase::Failed),
        ]);
        assert_eq!(icon_state(&partial), IconState::Degraded);
        let draining = state(vec![repo("a/b", true, Phase::Draining)]);
        assert_eq!(icon_state(&draining), IconState::Degraded);
        let mut retrying = repo("a/b", true, Phase::Running);
        retrying.failing_slots = 1;
        assert_eq!(icon_state(&state(vec![retrying])), IconState::Degraded);
    }

    #[test]
    fn icon_is_red_only_when_every_enabled_repo_failed() {
        let s = state(vec![
            repo("a/b", true, Phase::Failed),
            repo("a/c", false, Phase::Idle),
        ]);
        assert_eq!(icon_state(&s), IconState::Error);
    }

    #[test]
    fn icon_is_grey_when_paused_or_nothing_is_enabled() {
        let mut s = state(vec![repo("a/b", true, Phase::Failed)]);
        s.paused = true;
        assert_eq!(icon_state(&s), IconState::Paused);
        assert_eq!(icon_state(&state(vec![])), IconState::Paused);
        let off = state(vec![repo("a/b", false, Phase::Idle)]);
        assert_eq!(icon_state(&off), IconState::Paused);
    }

    #[test]
    fn quitting_shows_yellow_and_offers_no_second_quit() {
        let mut s = state(vec![repo("a/b", true, Phase::Draining)]);
        s.quitting = true;
        assert_eq!(icon_state(&s), IconState::Degraded);
        let items = menu(&s, false, false);
        assert!(items.iter().any(|i| matches!(
            i,
            Item::Button { id, enabled: false, .. } if id == "quit"
        )));
    }

    #[test]
    fn status_line_counts_what_runs_fails_and_drains() {
        let s = state(vec![
            repo("a/b", true, Phase::Running),
            repo("a/c", true, Phase::Failed),
            repo("a/d", true, Phase::Draining),
            repo("a/e", false, Phase::Idle),
        ]);
        assert_eq!(
            status_line(&s),
            "1 of 3 repos running \u{b7} 4 of 12 slots up, 1 failed, 1 draining"
        );
        assert_eq!(status_line(&state(vec![])), "No repositories configured");
    }

    #[test]
    fn menu_has_a_check_item_per_repo_whose_click_flips_it() {
        let s = state(vec![
            repo("a/b", true, Phase::Running),
            repo("a/c", false, Phase::Idle),
        ]);
        let items = menu(&s, false, false);
        let checks: Vec<(&str, bool)> = items
            .iter()
            .filter_map(|i| match i {
                Item::Check { id, checked, .. } => Some((id.as_str(), *checked)),
                _ => None,
            })
            .collect();
        assert_eq!(checks, vec![("repo-off:a/b", true), ("repo-on:a/c", false)]);
        assert_eq!(
            parse_id("repo-off:a/b"),
            Some(Action::SetEnabled {
                id: "a/b".into(),
                enabled: false
            })
        );
        assert_eq!(
            parse_id("repo-on:a/c"),
            Some(Action::SetEnabled {
                id: "a/c".into(),
                enabled: true
            })
        );
    }

    #[test]
    fn pause_item_toggles_with_the_state() {
        let mut s = state(vec![]);
        let find = |s: &TrayState| {
            menu(s, false, false)
                .into_iter()
                .find_map(|i| match i {
                    Item::Button { id, text, .. } if id == "pause" || id == "resume" => {
                        Some((id, text))
                    }
                    _ => None,
                })
                .unwrap()
        };
        assert_eq!(find(&s), ("pause".into(), "Pause all".into()));
        s.paused = true;
        assert_eq!(find(&s), ("resume".into(), "Resume all".into()));
        assert_eq!(parse_id("pause"), Some(Action::Pause));
        assert_eq!(parse_id("resume"), Some(Action::Resume));
    }

    fn settings_button(items: Vec<Item>) -> (String, bool) {
        items
            .into_iter()
            .find_map(|i| match i {
                Item::Button { id, text, enabled } if id == "settings" => Some((text, enabled)),
                _ => None,
            })
            .unwrap()
    }

    #[test]
    fn settings_is_offered_in_the_menu() {
        let shown = settings_button(menu(&state(vec![]), false, false));
        assert_eq!(shown, ("Open settings".into(), true));
        let shown = settings_button(menu(&state(vec![]), true, false));
        assert_eq!(shown, ("Settings are open".into(), false));
    }

    #[test]
    fn a_second_settings_window_is_not_offered_while_one_is_open() {
        assert_eq!(
            settings_button(settings_items(true, false, false)),
            ("Open settings".into(), true)
        );
        assert_eq!(
            settings_button(settings_items(true, true, false)),
            ("Settings are open".into(), false)
        );
    }

    #[test]
    fn a_failed_start_adds_an_entry_that_opens_the_log() {
        let has = |items: &[Item]| {
            items.iter().any(|i| matches!(
                i,
                Item::Button { id, enabled: true, text } if id == "settings-failed" && text.contains("open log")
            ))
        };
        assert!(!has(&menu(&state(vec![]), false, false)));
        assert!(has(&menu(&state(vec![]), false, true)));
        assert_eq!(parse_id("settings-failed"), Some(Action::OpenLog));
    }

    #[test]
    fn the_menu_ends_with_log_and_quit_and_every_button_id_parses() {
        let items = menu(
            &state(vec![repo("a/b", true, Phase::Running)]),
            false,
            false,
        );
        assert!(matches!(items.last(), Some(Item::Button { id, .. }) if id == "quit"));
        for i in &items {
            match i {
                Item::Button { id, .. } | Item::Check { id, .. } => {
                    assert!(parse_id(id).is_some(), "{id}")
                }
                _ => {}
            }
        }
        assert_eq!(parse_id("log"), Some(Action::OpenLog));
        assert_eq!(parse_id("nonsense"), None);
    }
}
