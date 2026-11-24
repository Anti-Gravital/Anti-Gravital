//! Reusable widgets of the interactive interface.
//!
//! Every style comes from [`Theme`]: no hard-coded colours, no literal style
//! constructors and no `Modifier::*` literal. Components are pure renderers
//! over a `Frame`: no I/O, no global state, no threads. Glyphs are ASCII (or
//! box-drawing, emitted by `ratatui` itself) and every status carries a symbol
//! *and* a word, so colour is never the only channel of information.

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};
use ratatui::Frame;

use super::theme::Theme;

/// Semantic tone of a status badge (mapped to a theme token, never to a colour).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    Ok,
    Warn,
    Error,
    Idle,
    Unknown,
}

/// Animation gate. `Reduced` freezes the spinner on its first frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Motion {
    Full,
    Reduced,
}

/// A titled border. Returns the inner area for the caller's content.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Panel<'a> {
    pub(crate) title: &'a str,
}

impl Panel<'_> {
    /// Draws the border and title, returning the drawable interior.
    pub(crate) fn render(self, frame: &mut Frame, area: Rect, theme: &Theme) -> Rect {
        let block = Block::bordered()
            .border_style(theme.border)
            .title(Span::styled(self.title, theme.panel_title));
        let inner = block.inner(area);
        frame.render_widget(block, area);
        inner
    }
}

/// A status marker: ASCII glyph + word + token style (never colour alone).
#[derive(Debug, Clone, Copy)]
pub(crate) struct StatusBadge<'a> {
    pub(crate) glyph: &'a str,
    pub(crate) label: &'a str,
    pub(crate) tone: Tone,
}

impl StatusBadge<'_> {
    /// Renders `glyph label` inside `area`.
    pub(crate) fn render(self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let style = match self.tone {
            Tone::Ok => theme.badge_ok,
            Tone::Warn | Tone::Unknown => theme.badge_warn,
            Tone::Error => theme.badge_error,
            Tone::Idle => theme.badge_idle,
        };
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                format!("{} {}", self.glyph, self.label),
                style,
            ))),
            area,
        );
    }
}

/// One key/value row of a [`KeyValueList`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct Row<'a> {
    pub(crate) key: &'a str,
    pub(crate) value: &'a str,
}

/// A key/value list with a bounded scroll window.
///
/// The focused row carries both a `> ` marker and `theme.selected`; unfocused
/// rows use `theme.plain`. `offset` is always clamped into `[0, len - visible]`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct KeyValueList<'a> {
    pub(crate) title: &'a str,
    pub(crate) rows: &'a [Row<'a>],
    /// `usize::MAX` means "no row focused" (used for the unfocused panel).
    pub(crate) selected: usize,
    pub(crate) offset: usize,
}

impl<'a> KeyValueList<'a> {
    /// Largest legal offset for `height` visible interior rows.
    pub(crate) fn max_offset(&self, height: u16) -> usize {
        self.rows.len().saturating_sub(height as usize)
    }

    /// Moves `offset` so that `selected` is visible and in bounds.
    pub(crate) fn ensure_visible(&mut self, height: u16) {
        let visible = height as usize;
        let max = self.max_offset(height);
        if visible == 0 || self.selected >= self.rows.len() {
            self.offset = 0;
            return;
        }
        if self.selected < self.offset {
            self.offset = self.selected;
        } else if self.selected >= self.offset + visible {
            self.offset = self.selected + 1 - visible;
        }
        if self.offset > max {
            self.offset = max;
        }
    }

    /// Draws the panel and its visible rows. The offset is self-correcting, so
    /// the view stays pure (it never mutates the model).
    pub(crate) fn render(&self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let inner = Panel { title: self.title }.render(frame, area, theme);
        let visible = inner.height as usize;
        let max = self.max_offset(inner.height);
        let selection = if self.selected < self.rows.len() {
            Some(self.selected)
        } else {
            None
        };
        let mut offset = self.offset.min(max);
        if let Some(selected) = selection {
            if visible > 0 {
                if selected < offset {
                    offset = selected;
                } else if selected >= offset + visible {
                    offset = selected + 1 - visible;
                }
            }
        }
        let lines: Vec<Line<'a>> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(index, _)| *index >= offset)
            .take(visible)
            .map(|(index, row)| {
                let focused = selection == Some(index);
                let marker = if focused { "> " } else { "  " };
                let style = if focused { theme.selected } else { theme.plain };
                Line::from(vec![
                    Span::styled(format!("{marker}{:<22}", row.key), style),
                    Span::styled(row.value.to_owned(), style),
                ])
            })
            .collect();
        frame.render_widget(Paragraph::new(lines), inner);
    }
}

/// Honest ASCII progress bar: `#` filled, `-` empty. `NaN` maps to zero.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ProgressBar<'a> {
    pub(crate) label: &'a str,
    pub(crate) ratio: f64,
}

impl ProgressBar<'_> {
    /// Number of cells in the bar.
    pub(crate) const WIDTH: usize = 10;

    /// Renders `label [####------]`. The ratio is clamped to `[0.0, 1.0]`.
    pub(crate) fn render(self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let ratio = if self.ratio.is_finite() {
            self.ratio.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let filled = ((ratio * Self::WIDTH as f64).floor() as usize).min(Self::WIDTH);
        let filled_part = format!("[{}", "#".repeat(filled));
        let empty_part = format!("{}]", "-".repeat(Self::WIDTH - filled));
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::raw(self.label),
                Span::raw(" "),
                Span::styled(filled_part, theme.progress_filled),
                Span::styled(empty_part, theme.progress_empty),
            ])),
            area,
        );
    }
}

/// Four ASCII frames; `Reduced` freezes on the first one. No threads or timers.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Spinner {
    pub(crate) tick: u64,
    pub(crate) motion: Motion,
}

impl Spinner {
    /// Deterministic frames: a tick always selects the same glyph.
    pub(crate) const FRAMES: [&'static str; 4] = ["|", "/", "-", "\\"];

    /// Current glyph for this tick and motion gate.
    pub(crate) fn glyph(&self) -> &'static str {
        if self.motion == Motion::Reduced {
            Self::FRAMES[0]
        } else {
            Self::FRAMES[(self.tick % Self::FRAMES.len() as u64) as usize]
        }
    }

    /// Renders the spinner glyph inside `area`.
    pub(crate) fn render(self, frame: &mut Frame, area: Rect, theme: &Theme) {
        frame.render_widget(
            Paragraph::new(Span::styled(self.glyph(), theme.label)),
            area,
        );
    }
}

/// Centred help popup. Clears the area, then draws a titled box.
#[derive(Debug, Clone, Copy)]
pub(crate) struct HelpOverlay<'a> {
    pub(crate) title: &'a str,
    pub(crate) lines: &'a [Line<'a>],
}

impl HelpOverlay<'_> {
    /// Draws the overlay over `area` (normally the whole frame).
    pub(crate) fn render(self, frame: &mut Frame, area: Rect, theme: &Theme) {
        frame.render_widget(Clear, area);
        let width = area.width.min(72).max(24);
        let height = (self.lines.len() as u16 + 2).min(area.height.max(3));
        let x = area.x + (area.width.saturating_sub(width)) / 2;
        let y = area.y + (area.height.saturating_sub(height)) / 2;
        let popup = Rect {
            x,
            y,
            width,
            height,
        };
        let block = Block::bordered()
            .border_style(theme.overlay_border)
            .title(Span::styled(self.title, theme.panel_title));
        let inner = block.inner(popup);
        frame.render_widget(block, popup);
        frame.render_widget(
            Paragraph::new(self.lines.to_vec()).style(theme.overlay),
            inner,
        );
    }
}

/// Renders the full status legend: symbol + word for every tone. Used by the
/// help overlay so colour is never the only channel of information.
pub(crate) fn render_tone_legend(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    labels: [(&str, &str); 5],
) {
    let tones = [Tone::Ok, Tone::Warn, Tone::Error, Tone::Idle, Tone::Unknown];
    let widths = [
        Constraint::Length(12),
        Constraint::Length(12),
        Constraint::Length(12),
        Constraint::Length(12),
        Constraint::Length(14),
    ];
    let rects: [Rect; 5] = Layout::horizontal(widths).areas(area);
    for ((glyph, label), (tone, rect)) in
        labels.into_iter().zip(tones.into_iter().zip(rects.iter()))
    {
        StatusBadge { glyph, label, tone }.render(frame, *rect, theme);
    }
}

/// Convenience wrapper matching the design contract (`render_help`).
pub(crate) fn render_help(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    lines: &[Line<'_>],
    theme: &Theme,
) {
    HelpOverlay { title, lines }.render(frame, area, theme);
}
