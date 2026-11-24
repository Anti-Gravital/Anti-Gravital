//! Dashboard screen: three read-only panels plus a command launcher.
//!
//! The view is a projector of state: [`view`] only reads [`Model`], and
//! [`Model::update`] is a pure transition returning an [`Effect`]. There is no
//! file system access, no process execution, no sockets and no clock here. The
//! frontier (`tui/mod.rs`) builds the sanitised snapshot and executes the
//! returned command through the single `launch` executor.
//!
//! Colour and styles come exclusively from [`Theme`]; there are no hard-coded
//! colours and no literal style constructors.

use std::io;
use std::time::Duration;

use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::{Frame, Terminal};

use super::components::{
    self, KeyValueList, Motion, Panel, ProgressBar, Row, Spinner, StatusBadge, Tone,
};
use super::terminal::{CrosstermOps, Guard};
use super::text;
use super::theme::Theme;
use crate::config::{ConfigKey, ValueKind};

/// Named interval for the internal `Msg::Tick` (~10 fps). Not a crossterm event.
pub(crate) const TICK_INTERVAL_MS: u64 = 100;

/// One configuration key, already sanitised by [`snapshot_from_config`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConfigRow {
    pub(crate) key: &'static str,
    pub(crate) value: String,
}

/// One launcher entry. `command` is empty for `planned` capabilities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Action {
    pub(crate) label: &'static str,
    pub(crate) hint: &'static str,
    pub(crate) command: &'static str,
    pub(crate) note: &'static str,
}

impl Action {
    /// True when the capability is planned and emits no command.
    pub(crate) fn is_planned(&self) -> bool {
        self.command.is_empty()
    }
}

/// Honest project state. No PID, bind or "running" claim is fabricated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProjectView {
    pub(crate) name: String,
    pub(crate) template: Option<String>,
    pub(crate) state_glyph: &'static str,
    pub(crate) state_label: &'static str,
    pub(crate) tone: Tone,
    pub(crate) detail: String,
}

/// Plain, clonable data injected from the frontier. The view never reads disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DashboardSnapshot {
    pub(crate) project: ProjectView,
    pub(crate) config: Vec<ConfigRow>,
    pub(crate) actions: Vec<Action>,
}

/// Masks a value by key identity and type. No file is ever opened (S-2/SEN-01).
///
/// Path keys are replaced by a marker; suspicious text is hidden; absolute
/// paths are redacted. Bind, bool and integer values are kept because their
/// closed schema excludes secrets.
fn redact_value(key: ConfigKey, value: &str) -> String {
    // Identity first: PEM path keys are never copied to the buffer.
    if matches!(
        key,
        ConfigKey::AuthPublicKeyPath | ConfigKey::TlsCertPath | ConfigKey::TlsKeyPath
    ) {
        return if value.trim().is_empty() {
            text::CONFIG_MASK_UNSET
        } else {
            text::CONFIG_MASK_FILE
        }
        .to_owned();
    }
    let clean: String = value.chars().filter(|c| !c.is_control()).collect();
    if key.kind() == ValueKind::StringList {
        let count = if clean.trim().is_empty() {
            0
        } else {
            clean.split(',').count()
        };
        return format!(
            "{}{}{}",
            text::CONFIG_LIST_PREFIX,
            count,
            text::CONFIG_LIST_SUFFIX
        );
    }
    if key.kind() == ValueKind::String {
        let lower = clean.to_ascii_lowercase();
        let sensitive = lower.contains("-----begin")
            || lower.contains("bearer ")
            || lower.contains("token=")
            || lower.contains("password=")
            || lower.contains("secret")
            || clean.contains('@');
        let path_like = clean.contains('/') || clean.contains('\\') || clean.contains(":\\");
        if sensitive {
            return text::CONFIG_MASK_HIDDEN.to_owned();
        }
        if path_like {
            return text::CONFIG_MASK_REDACTED.to_owned();
        }
    }
    truncate(&clean, 48)
}

fn truncate(value: &str, max: usize) -> String {
    let chars: Vec<char> = value.chars().collect();
    if chars.len() <= max {
        return value.to_owned();
    }
    let mut out: String = chars[..max.saturating_sub(1)].iter().collect();
    out.push('~');
    out
}

/// Builds a snapshot from values already read by the executor layer.
///
/// `project_name` must be a bare `file_name()`, never a path (L-4/SEN-01).
pub(crate) fn snapshot_from_config(
    project_name: String,
    template: Option<String>,
    raw: Vec<(ConfigKey, String)>,
    in_project: bool,
) -> DashboardSnapshot {
    let config = raw
        .into_iter()
        .map(|(key, value)| ConfigRow {
            key: key.as_str(),
            value: redact_value(key, &value),
        })
        .collect();
    let project = if in_project {
        ProjectView {
            name: project_name,
            template,
            state_glyph: text::STATE_GLYPH_DETECTED,
            state_label: text::STATE_DETECTED,
            tone: Tone::Ok,
            detail: text::STATUS_DETECTED_HINT.to_owned(),
        }
    } else {
        ProjectView {
            name: project_name,
            template: None,
            state_glyph: text::STATE_GLYPH_NO_PROJECT,
            state_label: text::STATE_NO_PROJECT,
            tone: Tone::Idle,
            detail: text::STATUS_NO_PROJECT_HINT.to_owned(),
        }
    };
    DashboardSnapshot {
        project,
        config,
        actions: default_actions(),
    }
}

/// Literal commands only: `split_whitespace()` needs no quoted spaces.
/// `--output json` is used only for the versioned 0.2.0 read shapes.
fn default_actions() -> Vec<Action> {
    vec![
        Action {
            label: text::ACTION_DEVELOP,
            hint: text::ACTION_DEVELOP_HINT,
            command: "ag dev --no-interactive",
            note: "",
        },
        Action {
            label: text::ACTION_GENERATE,
            hint: text::ACTION_GENERATE_HINT,
            command: "ag generate --no-interactive",
            note: "",
        },
        Action {
            label: text::ACTION_SCHEMA_LINT,
            hint: text::ACTION_SCHEMA_LINT_HINT,
            command: "ag schema lint --output json",
            note: "",
        },
        Action {
            label: text::ACTION_WORKERS,
            hint: text::ACTION_WORKERS_HINT,
            command: "ag workers list --output json",
            note: "",
        },
        Action {
            label: text::ACTION_DESCRIBE,
            hint: text::ACTION_DESCRIBE_HINT,
            command: "ag describe --output json",
            note: "",
        },
        Action {
            label: text::ACTION_CONFIG_GET,
            hint: text::ACTION_CONFIG_GET_HINT,
            command: "ag config get bind --output json",
            note: "",
        },
        Action {
            label: text::ACTION_DOMAINS,
            hint: text::ACTION_DOMAINS_HINT,
            command: "ag domains list --no-interactive",
            note: "",
        },
        Action {
            label: text::ACTION_ENV_CHECK,
            hint: text::ACTION_ENV_CHECK_HINT,
            command: "ag env check --output json",
            note: "",
        },
        Action {
            label: text::ACTION_CLUSTER,
            hint: text::ACTION_CLUSTER_HINT,
            command: "",
            note: text::NOTICE_PLANNED_CLUSTER,
        },
        Action {
            label: text::ACTION_FUNCTIONS,
            hint: text::ACTION_FUNCTIONS_HINT,
            command: "",
            note: text::NOTICE_PLANNED_FUNCTIONS,
        },
        Action {
            label: text::ACTION_PERSISTENCE,
            hint: text::ACTION_PERSISTENCE_HINT,
            command: "",
            note: text::NOTICE_PLANNED_PERSISTENCE,
        },
    ]
}

/// Pure dashboard transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Msg {
    Up,
    Down,
    Tab,
    Enter,
    Help,
    Tick,
    Back,
}

/// Work returned to the caller. Nothing here is executed inside the view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Effect {
    Launch(String),
    Notice(String),
    Quit,
}

#[derive(Debug, Clone)]
pub(crate) struct Model {
    snapshot: DashboardSnapshot,
    selected: usize,
    config_selected: usize,
    config_focus: bool,
    config_offset: usize,
    help: bool,
    tick: u64,
    notice: Option<String>,
    motion: Motion,
}

impl Model {
    pub(crate) fn new(snapshot: DashboardSnapshot, motion: Motion) -> Model {
        Model {
            snapshot,
            selected: 0,
            config_selected: 0,
            config_focus: false,
            config_offset: 0,
            help: false,
            tick: 0,
            notice: None,
            motion,
        }
    }

    /// Keeps the config scroll window in bounds using the shared component.
    fn sync_offset(&mut self) {
        const VISIBLE: u16 = 4;
        let placeholders: Vec<Row<'_>> = self
            .snapshot
            .config
            .iter()
            .map(|_| Row { key: "", value: "" })
            .collect();
        let mut list = KeyValueList {
            title: "",
            rows: &placeholders,
            selected: self.config_selected,
            offset: self.config_offset,
        };
        list.ensure_visible(VISIBLE);
        self.config_offset = list.offset;
    }

    /// Pure state transition; the only work is the returned `Effect`.
    pub(crate) fn update(&mut self, msg: Msg) -> Option<Effect> {
        match msg {
            Msg::Up => {
                if self.config_focus {
                    self.config_selected = self.config_selected.saturating_sub(1);
                } else {
                    self.selected = self.selected.saturating_sub(1);
                }
                self.sync_offset();
            }
            Msg::Down => {
                if self.config_focus {
                    if !self.snapshot.config.is_empty() {
                        self.config_selected =
                            (self.config_selected + 1).min(self.snapshot.config.len() - 1);
                    }
                } else if !self.snapshot.actions.is_empty() {
                    self.selected = (self.selected + 1).min(self.snapshot.actions.len() - 1);
                }
                self.sync_offset();
            }
            Msg::Tab => self.config_focus = !self.config_focus,
            Msg::Help => self.help = !self.help,
            Msg::Tick => {
                self.tick = self.tick.saturating_add(1);
                return None;
            }
            Msg::Back => return Some(Effect::Quit),
            Msg::Enter => {
                if self.config_focus {
                    self.notice = Some(text::CONFIG_READ_ONLY_NOTICE.to_owned());
                    return Some(Effect::Notice(text::CONFIG_READ_ONLY_NOTICE.to_owned()));
                }
                match self.snapshot.actions.get(self.selected) {
                    Some(action) if action.is_planned() => {
                        self.notice = Some(action.note.to_owned());
                        return Some(Effect::Notice(action.note.to_owned()));
                    }
                    Some(action) => {
                        return Some(Effect::Launch(action.command.to_owned()));
                    }
                    None => {}
                }
            }
        }
        None
    }
}

/// Keyboard-only mapping with the same contract as the home screen.
pub(crate) fn msg_for(key: KeyEvent) -> Option<Msg> {
    if key.kind != KeyEventKind::Press {
        return None;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Char('c') | KeyCode::Char('d') => Some(Msg::Back),
            _ => None,
        };
    }
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => Some(Msg::Up),
        KeyCode::Down | KeyCode::Char('j') => Some(Msg::Down),
        KeyCode::Tab => Some(Msg::Tab),
        KeyCode::Enter => Some(Msg::Enter),
        KeyCode::Char('?') => Some(Msg::Help),
        KeyCode::Esc | KeyCode::Char('q') => Some(Msg::Back),
        _ => None,
    }
}

/// Draws the dashboard. Reads the model and nothing else.
pub(crate) fn view(frame: &mut Frame, model: &Model, theme: &Theme) {
    let [header, status, config, actions, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(6),
        Constraint::Min(6),
        Constraint::Min(6),
        Constraint::Length(3),
    ])
    .areas(frame.area());

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(text::PRODUCT, theme.title),
            Span::raw("  |  "),
            Span::styled(text::DASHBOARD_TITLE, theme.title),
            Span::raw("  |  "),
            Span::styled(env!("CARGO_PKG_VERSION"), theme.hint),
        ]))
        .block(Block::bordered().border_style(theme.border)),
        header,
    );

    render_status(frame, model, status, theme);

    let config_rows: Vec<Row<'_>> = model
        .snapshot
        .config
        .iter()
        .map(|row| Row {
            key: row.key,
            value: row.value.as_str(),
        })
        .collect();
    let config_title = if model.config_focus {
        format!(">> {} <<", text::DASH_CONFIG_TITLE)
    } else {
        text::DASH_CONFIG_TITLE.to_owned()
    };
    KeyValueList {
        title: &config_title,
        rows: &config_rows,
        selected: if model.config_focus {
            model.config_selected
        } else {
            usize::MAX
        },
        offset: model.config_offset,
    }
    .render(frame, config, theme);

    let action_keys: Vec<String> = model
        .snapshot
        .actions
        .iter()
        .enumerate()
        .map(|(index, action)| format!("[{}] {}", index + 1, action.label))
        .collect();
    let action_values: Vec<String> = model
        .snapshot
        .actions
        .iter()
        .map(|action| {
            if action.is_planned() {
                format!("{} {}", text::PLANNED_MARK, action.hint)
            } else {
                format!("{}  {}", action.command, action.hint)
            }
        })
        .collect();
    let action_rows: Vec<Row<'_>> = action_keys
        .iter()
        .zip(action_values.iter())
        .map(|(key, value)| Row {
            key: key.as_str(),
            value: value.as_str(),
        })
        .collect();
    let actions_title = if model.config_focus {
        text::DASH_ACTIONS_TITLE.to_owned()
    } else {
        format!(">> {} <<", text::DASH_ACTIONS_TITLE)
    };
    KeyValueList {
        title: &actions_title,
        rows: &action_rows,
        selected: if model.config_focus {
            usize::MAX
        } else {
            model.selected
        },
        offset: 0,
    }
    .render(frame, actions, theme);

    frame.render_widget(
        Paragraph::new(Span::styled(text::KEYS_DASH, theme.hint))
            .block(Block::bordered().border_style(theme.border)),
        footer,
    );

    if model.help {
        let lines = vec![
            Line::from(Span::styled(text::HELP_SYMBOLS, theme.label)),
            Line::from(Span::styled(text::HELP_READ_ONLY, theme.hint)),
            Line::from(Span::styled(text::HELP_HONESTY, theme.hint)),
            Line::from(Span::styled(text::KEYS_DASH, theme.hint)),
        ];
        components::render_help(frame, frame.area(), text::DASH_HELP_TITLE, &lines, theme);
        let [_, legend_area] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(frame.area());
        components::render_tone_legend(
            frame,
            legend_area,
            theme,
            [
                (text::TONE_GLYPH_OK, text::TONE_OK),
                (text::TONE_GLYPH_WARN, text::TONE_WARN),
                (text::TONE_GLYPH_ERROR, text::TONE_ERROR),
                (text::TONE_GLYPH_IDLE, text::TONE_IDLE),
                (text::TONE_GLYPH_UNKNOWN, text::TONE_UNKNOWN),
            ],
        );
    }
}

fn render_status(frame: &mut Frame, model: &Model, area: Rect, theme: &Theme) {
    let inner = Panel {
        title: text::DASH_STATUS_TITLE,
    }
    .render(frame, area, theme);
    let [line1, line2, line3, _] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(inner);

    let [badge_area, name_area] =
        Layout::horizontal([Constraint::Length(13), Constraint::Min(0)]).areas(line1);
    StatusBadge {
        glyph: model.snapshot.project.state_glyph,
        label: model.snapshot.project.state_label,
        tone: model.snapshot.project.tone,
    }
    .render(frame, badge_area, theme);
    frame.render_widget(
        Paragraph::new(Span::styled(
            model.snapshot.project.name.clone(),
            theme.label,
        )),
        name_area,
    );

    let [detail_area, bar_area] =
        Layout::horizontal([Constraint::Min(0), Constraint::Length(22)]).areas(line2);
    let template = model
        .snapshot
        .project
        .template
        .as_deref()
        .unwrap_or(text::DASH_UNKNOWN_VALUE);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(text::TEMPLATE_LABEL, theme.hint),
            Span::raw(": "),
            Span::raw(template.to_owned()),
            Span::raw("  "),
            Span::raw(model.snapshot.project.detail.clone()),
        ])),
        detail_area,
    );
    let len = model.snapshot.config.len();
    let ratio = if len == 0 {
        0.0
    } else {
        let first = model.config_offset.min(len - 1);
        (first + 1) as f64 / len as f64
    };
    ProgressBar {
        label: text::PROGRESS_CONFIG_LABEL,
        ratio,
    }
    .render(frame, bar_area, theme);

    let [primary_area, spinner_area] =
        Layout::horizontal([Constraint::Min(0), Constraint::Length(2)]).areas(line3);
    frame.render_widget(
        Paragraph::new(Span::styled(text::ACTION_PRIMARY, theme.label)),
        primary_area,
    );
    Spinner {
        tick: model.tick,
        motion: model.motion,
    }
    .render(frame, spinner_area, theme);
}

/// Runs the dashboard loop. The only place that touches the terminal.
///
/// `poll` timeout drives the internal `Msg::Tick` (~10 fps). Under reduced
/// motion there are no ticks and the spinner stays on its first frame. The
/// notice is printed only after the terminal guard has been dropped.
pub(crate) fn run_dashboard(
    snapshot: DashboardSnapshot,
    theme: Theme,
    motion: Motion,
) -> io::Result<Option<String>> {
    let mut model = Model::new(snapshot, motion);
    let outcome = {
        let _guard = Guard::enter(CrosstermOps)?;
        let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
        loop {
            terminal.draw(|frame| view(frame, &model, &theme))?;
            if event::poll(Duration::from_millis(TICK_INTERVAL_MS))? {
                let Event::Key(key) = event::read()? else {
                    continue;
                };
                let Some(msg) = msg_for(key) else {
                    continue;
                };
                match model.update(msg) {
                    Some(Effect::Launch(command)) => break Some(command),
                    Some(Effect::Quit) => break None,
                    Some(Effect::Notice(_)) | None => {}
                }
            } else if motion == Motion::Full {
                model.update(Msg::Tick);
            }
        }
    };
    if let Some(note) = model.notice.take() {
        println!("{}{}", text::NOTICE_PREFIX, note);
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;

    fn snapshot() -> DashboardSnapshot {
        snapshot_from_config(
            "demo-api".to_owned(),
            Some("rust-axum".to_owned()),
            vec![
                (ConfigKey::Bind, "127.0.0.1:8080".to_owned()),
                (
                    ConfigKey::TlsKeyPath,
                    "/home/user/secrets/CANARY-SECRET.pem".to_owned(),
                ),
                (ConfigKey::CorsAllowOrigins, "a,b,c".to_owned()),
            ],
            true,
        )
    }

    fn screen(model: &Model, theme: &Theme) -> String {
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).expect("terminal");
        terminal
            .draw(|frame| view(frame, model, theme))
            .expect("draw");
        let buffer = terminal.backend().buffer();
        let width = buffer.area.width as usize;
        buffer
            .content()
            .chunks(width)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn snapshot_has_three_panels_and_at_least_four_actions() {
        let model = Model::new(snapshot(), Motion::Full);
        let text_screen = screen(&model, &Theme::color());
        assert!(text_screen.contains(text::DASH_STATUS_TITLE));
        assert!(text_screen.contains(text::DASH_CONFIG_TITLE));
        assert!(text_screen.contains(text::DASH_ACTIONS_TITLE));
        assert!(model.snapshot.actions.len() >= 4);
    }

    #[test]
    fn secrets_and_absolute_paths_never_reach_the_buffer() {
        let model = Model::new(snapshot(), Motion::Full);
        let text_screen = screen(&model, &Theme::color());
        assert!(!text_screen.contains("CANARY-SECRET"), "{text_screen}");
        assert!(!text_screen.contains("/home/"), "{text_screen}");
        assert!(
            text_screen.contains(text::CONFIG_MASK_FILE),
            "{text_screen}"
        );
        assert!(text_screen.contains("<list:3>"), "{text_screen}");
    }

    #[test]
    fn planned_actions_emit_a_notice_and_no_command() {
        let model = Model::new(snapshot(), Motion::Full);
        let planned_index = model
            .snapshot
            .actions
            .iter()
            .position(|action| action.is_planned())
            .expect("planned action");
        let mut model = model;
        for _ in 0..planned_index {
            model.update(Msg::Down);
        }
        assert!(matches!(model.update(Msg::Enter), Some(Effect::Notice(_))));
    }

    #[test]
    fn real_actions_are_literal_and_tokenizable() {
        let model = Model::new(snapshot(), Motion::Full);
        for action in model.snapshot.actions.iter().filter(|a| !a.is_planned()) {
            assert!(action.command.starts_with("ag "));
            assert!(!action.command.contains('"'));
            assert!(!action.command.contains('\''));
            assert!(!action.command.split_whitespace().any(|t| t.is_empty()));
        }
    }

    #[test]
    fn tick_is_pure_and_never_emits_work() {
        let mut model = Model::new(snapshot(), Motion::Full);
        for _ in 0..40 {
            assert_eq!(model.update(Msg::Tick), None);
        }
        assert_eq!(model.tick, 40);
    }

    #[test]
    fn spinner_glyphs_are_deterministic_and_ascii() {
        let spinner = Spinner {
            tick: 0,
            motion: Motion::Full,
        };
        assert_eq!(spinner.glyph(), "|");
        assert_eq!(
            Spinner {
                tick: 1,
                motion: Motion::Full
            }
            .glyph(),
            "/"
        );
        let reduced = Spinner {
            tick: 7,
            motion: Motion::Reduced,
        };
        assert_eq!(reduced.glyph(), "|");
    }

    #[test]
    fn config_scroll_offset_is_bounded() {
        let rows: Vec<Row<'_>> = (0..21)
            .map(|i| Row {
                key: "key",
                value: if i == 0 { "v" } else { "x" },
            })
            .collect();
        let mut list = KeyValueList {
            title: "t",
            rows: &rows,
            selected: 0,
            offset: 0,
        };
        assert_eq!(list.max_offset(4), 17);
        list.selected = 20;
        list.ensure_visible(20);
        assert!(list.offset <= 17);
    }
}
