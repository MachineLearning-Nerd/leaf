// Table of Contents modal component
use super::theme::{Styles, Theme};
use crate::formats::epub::TocEntry;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Frame,
};

/// Table of Contents view state
pub struct TocView {
    pub selected: usize,
    pub scroll_offset: usize,
}

impl TocView {
    pub fn new() -> Self {
        Self {
            selected: 0,
            scroll_offset: 0,
        }
    }

    /// Move selection down
    pub fn select_next(&mut self, max: usize) {
        if self.selected + 1 < max {
            self.selected += 1;
        }
    }

    /// Move selection up
    pub fn select_previous(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    /// Move selection down by page
    pub fn page_down(&mut self, max: usize, page_size: usize) {
        self.selected = (self.selected + page_size).min(max.saturating_sub(1));
    }

    /// Move selection up by page
    pub fn page_up(&mut self, page_size: usize) {
        self.selected = self.selected.saturating_sub(page_size);
    }

    /// Jump to first item
    pub fn select_first(&mut self) {
        self.selected = 0;
    }

    /// Jump to last item
    pub fn select_last(&mut self, max: usize) {
        self.selected = max.saturating_sub(1);
    }

    /// Get currently selected index
    pub fn selected_index(&self) -> usize {
        self.selected
    }

    /// Set selection to specific index
    pub fn set_selected(&mut self, index: usize) {
        self.selected = index;
    }

    /// Reset to first item
    pub fn reset(&mut self) {
        self.selected = 0;
        self.scroll_offset = 0;
    }
}

/// Render the TOC modal overlay
pub fn render_toc_modal(
    frame: &mut Frame,
    toc_entries: &[TocEntry],
    current_chapter: usize,
    toc_view: &TocView,
) {
    let theme = Theme::default();
    let styles = Styles::from_theme(&theme);

    // Create a centered modal (60% width, 80% height)
    let area = frame.size();
    let modal_area = centered_rect(60, 80, area);

    // Create dimmed background
    render_backdrop(frame, area, &theme);

    // Create TOC list items with tree structure
    let mut items: Vec<ListItem> = Vec::new();
    for (idx, entry) in toc_entries.iter().enumerate() {
        let is_current = entry.spine_index == current_chapter;
        let is_selected = idx == toc_view.selected;

        // Create tree structure based on level
        let tree_chars = if entry.level > 0 {
            let indent = "  ".repeat(entry.level.saturating_sub(1));
            format!("{}├─ ", indent)
        } else {
            String::new()
        };

        // Add current chapter indicator
        let prefix = if is_current {
            Span::styled("▶ ", styles.progress_complete.add_modifier(Modifier::BOLD))
        } else {
            Span::styled("  ", styles.normal)
        };

        // Build the line with proper styling
        let mut line_spans = vec![prefix];

        // Add tree structure
        if !tree_chars.is_empty() {
            line_spans.push(Span::styled(tree_chars, styles.dim));
        }

        // Add chapter title with appropriate style
        let title_style = if is_selected {
            styles.header.add_modifier(Modifier::REVERSED | Modifier::BOLD)
        } else if is_current {
            styles.progress_complete
        } else if entry.level == 0 {
            styles.h3  // Top-level items more prominent
        } else {
            styles.normal
        };

        line_spans.push(Span::styled(entry.title.clone(), title_style));

        items.push(ListItem::new(Line::from(line_spans)));
    }

    // Create the list widget
    let toc_list = List::new(items)
        .block(
            Block::default()
                .title("📖 Table of Contents")
                .title_alignment(Alignment::Center)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.accent_primary))
                .style(Style::default().bg(theme.background)),
        )
        .highlight_style(styles.header.add_modifier(Modifier::BOLD))
        .highlight_symbol(">> ");

    // Create list state for rendering
    let mut list_state = ListState::default();
    list_state.select(Some(toc_view.selected));

    // Render the list
    frame.render_stateful_widget(toc_list, modal_area, &mut list_state);

    // Render help text at bottom
    render_toc_help(frame, modal_area, &styles);
}

/// Render dimmed backdrop behind modal
fn render_backdrop(frame: &mut Frame, area: Rect, theme: &Theme) {
    let backdrop = Block::default().style(Style::default().bg(theme.background));
    frame.render_widget(backdrop, area);
}

/// Render help text at bottom of modal
fn render_toc_help(frame: &mut Frame, area: Rect, styles: &Styles) {
    // Calculate position for help text (bottom of modal)
    let help_area = Rect {
        x: area.x + 2,
        y: area.y + area.height.saturating_sub(2),
        width: area.width.saturating_sub(4),
        height: 1,
    };

    let help_text = Line::from(vec![
        Span::styled("j/k:", styles.footer_text),
        Span::styled(" navigate  ", styles.footer_help),
        Span::styled("g/G:", styles.footer_text),
        Span::styled(" first/last  ", styles.footer_help),
        Span::styled("Enter:", styles.footer_text),
        Span::styled(" jump  ", styles.footer_help),
        Span::styled("Esc/t:", styles.footer_text),
        Span::styled(" close", styles.footer_help),
    ]);

    let help_widget = Paragraph::new(help_text).alignment(Alignment::Center);

    frame.render_widget(help_widget, help_area);
}

/// Helper function to create a centered rectangle
fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical_layout[1])[1]
}
