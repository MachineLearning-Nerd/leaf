// Reader view component
use super::app::AppState;
use super::theme::{Markers, Styles, Theme};
use super::toc;
use super::ai_chat;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

/// Render the main reader view with enhanced styling
pub fn render(frame: &mut Frame, app: &AppState) {
    let theme = Theme::default();
    let styles = Styles::from_theme(&theme);

    let area = frame.size();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(0),     // Content
            Constraint::Length(4), // Footer (increased for progress bar)
        ])
        .split(area);

    render_header(frame, app, chunks[0], &theme, &styles);
    render_content(frame, app, chunks[1]);
    render_footer(frame, app, chunks[2], &theme, &styles);

    // Render TOC modal overlay if open
    if app.toc_open {
        if let Some(toc_entries) = app.get_toc_entries() {
            toc::render_toc_modal(frame, &toc_entries, app.current_chapter, &app.toc_view);
        }
    }

    // Render AI chat modal overlay if open
    if app.ai_chat_open {
        ai_chat::render_ai_chat_modal(frame, &app.ai_chat_state, &app.ai_chat_state.input_buffer);
    }
}

/// Render the header with styled book title and author
fn render_header(frame: &mut Frame, app: &AppState, area: Rect, _theme: &Theme, styles: &Styles) {
    let title_line = if let Ok(metadata) = app.metadata() {
        let mut spans = vec![
            Span::styled("🍃 ", styles.header),
            Span::styled(metadata.title, styles.header),
        ];

        if let Some(author) = metadata.author {
            spans.push(Span::styled(" by ", styles.footer_help));
            spans.push(Span::styled(author, styles.emphasis));
        }

        Line::from(spans)
    } else {
        Line::from(vec![
            Span::styled("🍃 ", styles.header),
            Span::styled("Leaf - Ebook Reader", styles.header),
        ])
    };

    let header = Paragraph::new(title_line)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(_theme.border)),
        );

    frame.render_widget(header, area);
}

/// Render the main content area with styled text
fn render_content(frame: &mut Frame, app: &AppState, area: Rect) {
    let height = area.height as usize;

    // Get visible lines based on scroll position
    let start = app.scroll_offset;
    let end = (start + height).min(app.current_content.len());
    let visible_lines: Vec<Line> = app.current_content[start..end]
        .iter()
        .cloned()
        .collect();

    // Add reading margins for better text flow
    let content_area = add_reading_margins(area);

    let content = Paragraph::new(visible_lines)
        .wrap(Wrap { trim: false })
        .block(Block::default().borders(Borders::NONE));

    frame.render_widget(content, content_area);
}

/// Add subtle margins for better readability
fn add_reading_margins(area: Rect) -> Rect {
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(2),    // Left margin
            Constraint::Min(0),       // Content
            Constraint::Length(2),    // Right margin
        ])
        .split(area);

    horizontal[1]
}

/// Render the footer with enhanced progress bar and navigation hints
fn render_footer(frame: &mut Frame, app: &AppState, area: Rect, theme: &Theme, styles: &Styles) {

    // Calculate reading progress
    let total_lines = app.current_content.len();
    let current_line = app.scroll_offset + 1;
    let progress_percent = if total_lines > 0 {
        ((current_line as f64 / total_lines as f64) * 100.0) as u8
    } else {
        0
    };

    // Chapter and position info
    let chapter_info = format!(
        "Chapter {}/{}  {}%",
        app.current_chapter + 1,
        app.reader.chapter_count(),
        progress_percent
    );

    // Create progress bar
    let progress_bar = create_progress_bar(progress_percent, area.width as usize - 4, theme, styles);

    // Navigation help
    let help_text = " t:toc  j/k:scroll  n/p:chapter  g/G:first/last  q:quit ";

    let footer_text = vec![
        Line::from(vec![Span::styled(chapter_info, styles.footer_text)]),
        progress_bar,
        Line::from(vec![Span::styled(help_text, styles.footer_help)]),
    ];

    let footer = Paragraph::new(footer_text)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::TOP)
                .border_style(Style::default().fg(theme.border)),
        );

    frame.render_widget(footer, area);
}

/// Create a visual progress bar
fn create_progress_bar(
    percent: u8,
    width: usize,
    _theme: &Theme,
    styles: &Styles,
) -> Line<'static> {
    let markers = Markers::default();

    // Reserve space for percentage display
    let bar_width = width.saturating_sub(10).max(20);
    let filled_width = (bar_width as f64 * (percent as f64 / 100.0)) as usize;
    let empty_width = bar_width.saturating_sub(filled_width);

    let mut spans = vec![Span::styled(" [", styles.footer_help)];

    // Filled portion
    if filled_width > 0 {
        spans.push(Span::styled(
            markers.progress_filled.repeat(filled_width),
            styles.progress_complete,
        ));
    }

    // Empty portion
    if empty_width > 0 {
        spans.push(Span::styled(
            markers.progress_empty.repeat(empty_width),
            styles.progress_incomplete,
        ));
    }

    spans.push(Span::styled("] ", styles.footer_help));

    Line::from(spans)
}
