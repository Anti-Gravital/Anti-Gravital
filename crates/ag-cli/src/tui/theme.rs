//! Visual styles of the interactive interface.
//!
//! Two themes exist: color and monochrome. The monochrome theme is selected
//! when `NO_COLOR` is set. No information is conveyed by color alone: the
//! selected row also carries a marker and errors also carry a text prefix.

use ratatui::style::{Color, Modifier, Style};

/// Styles used by every screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Theme {
    pub(crate) title: Style,
    pub(crate) label: Style,
    pub(crate) selected: Style,
    pub(crate) error: Style,
    pub(crate) hint: Style,
    pub(crate) border: Style,
    // Additive component tokens (dashboard / shared widgets). The six fields
    // above keep their names and values; every new style is defined here only.
    /// Unstyled rows (replaces literal `Style::new()` in views).
    pub(crate) plain: Style,
    /// Panel titles.
    pub(crate) panel_title: Style,
    /// Ok status badge.
    pub(crate) badge_ok: Style,
    /// Warning status badge.
    pub(crate) badge_warn: Style,
    /// Error status badge.
    pub(crate) badge_error: Style,
    /// Idle / unknown status badge.
    pub(crate) badge_idle: Style,
    /// Filled portion of an ASCII progress bar.
    pub(crate) progress_filled: Style,
    /// Empty portion of an ASCII progress bar.
    pub(crate) progress_empty: Style,
    /// Body of the help overlay.
    pub(crate) overlay: Style,
    /// Border of the help overlay.
    pub(crate) overlay_border: Style,
}

impl Theme {
    /// Theme for terminals where color is allowed.
    pub(crate) fn color() -> Theme {
        Theme {
            title: Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            label: Style::new().add_modifier(Modifier::BOLD),
            selected: Style::new().fg(Color::Black).bg(Color::Cyan),
            error: Style::new().fg(Color::Red).add_modifier(Modifier::BOLD),
            hint: Style::new().fg(Color::DarkGray),
            border: Style::new().fg(Color::DarkGray),
            plain: Style::new(),
            panel_title: Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            badge_ok: Style::new().fg(Color::Green).add_modifier(Modifier::BOLD),
            badge_warn: Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            badge_error: Style::new().fg(Color::Red).add_modifier(Modifier::BOLD),
            badge_idle: Style::new().fg(Color::DarkGray),
            progress_filled: Style::new().fg(Color::Cyan),
            progress_empty: Style::new().fg(Color::DarkGray),
            overlay: Style::new(),
            overlay_border: Style::new().fg(Color::DarkGray),
        }
    }

    /// Theme without any color, for `NO_COLOR`.
    pub(crate) fn monochrome() -> Theme {
        Theme {
            title: Style::new().add_modifier(Modifier::BOLD),
            label: Style::new().add_modifier(Modifier::BOLD),
            selected: Style::new().add_modifier(Modifier::REVERSED),
            error: Style::new().add_modifier(Modifier::BOLD),
            hint: Style::new(),
            border: Style::new(),
            plain: Style::new(),
            panel_title: Style::new().add_modifier(Modifier::BOLD),
            badge_ok: Style::new().add_modifier(Modifier::BOLD),
            badge_warn: Style::new().add_modifier(Modifier::BOLD),
            badge_error: Style::new().add_modifier(Modifier::BOLD),
            badge_idle: Style::new(),
            progress_filled: Style::new().add_modifier(Modifier::REVERSED),
            progress_empty: Style::new(),
            overlay: Style::new(),
            overlay_border: Style::new(),
        }
    }

    /// Picks the theme for the session.
    pub(crate) fn for_session(no_color: bool) -> Theme {
        if no_color {
            Theme::monochrome()
        } else {
            Theme::color()
        }
    }
}
