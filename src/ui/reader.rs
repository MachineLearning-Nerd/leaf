// Reader view component
use super::app::AppState;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

/// Render the main reader view
pub fn render(frame: &mut Frame, app: &AppState) {
    let area = frame.size();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(0),     // Content
            Constraint::Length(3), // Footer
        ])
        .split(area);

    render_header(frame, app, chunks[0]);
    render_content(frame, app, chunks[1]);
    render_footer(frame, app, chunks[2]);
}

/// Render the header with book title
fn render_header(frame: &mut Frame, app: &AppState, area: Rect) {
    let title = if let Ok(metadata) = app.metadata() {
        format!(
            "🍃 {} {}",
            metadata.title,
            metadata.author.map(|a| format!("by {}", a)).unwrap_or_default()
        )
    } else {
        "🍃 Leaf - Ebook Reader".to_string()
    };

    let header = Paragraph::new(title)
        .style(Style::default().fg(Color::Green))
        .block(Block::default().borders(Borders::BOTTOM));

    frame.render_widget(header, area);
}

/// Render the main content area
fn render_content(frame: &mut Frame, app: &AppState, area: Rect) {
    let height = area.height as usize;

    // Get visible lines based on scroll position
    let start = app.scroll_offset;
    let end = (start + height).min(app.current_content.len());
    let visible_lines: Vec<Line> = app.current_content[start..end]
        .iter()
        .map(|line| Line::from(line.clone()))
        .collect();

    let content = Paragraph::new(visible_lines)
        .wrap(Wrap { trim: false })
        .block(Block::default().borders(Borders::NONE));

    frame.render_widget(content, area);
}

/// Render the footer with navigation hints and chapter info
fn render_footer(frame: &mut Frame, app: &AppState, area: Rect) {
    let chapter_info = format!(
        "Chapter {}/{}  Line {}/{}",
        app.current_chapter + 1,
        app.reader.chapter_count(),
        app.scroll_offset + 1,
        app.current_content.len()
    );

    let help_text = " j/k:scroll  n/p:chapter  g/G:first/last  q:quit ";

    let footer_text = vec![
        Line::from(vec![
            Span::styled(
                chapter_info,
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![Span::styled(
            help_text,
            Style::default().fg(Color::DarkGray),
        )]),
    ];

    let footer = Paragraph::new(footer_text).block(Block::default().borders(Borders::TOP));

    frame.render_widget(footer, area);
}
