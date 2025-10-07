// AI chat modal UI component
use crate::ai::{AiChatState, ChatMessage, MessageRole};
use crate::ui::theme::{Styles, Theme};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

/// Render the AI chat modal overlay
pub fn render_ai_chat_modal(
    frame: &mut Frame,
    chat_state: &AiChatState,
    input_buffer: &str,
) {
    let theme = Theme::default();
    let styles = Styles::from_theme(&theme);

    // Create a centered modal (70% width, 85% height)
    let area = frame.size();
    let modal_area = centered_rect(70, 85, area);

    // Create dimmed backdrop
    render_backdrop(frame, area, &theme);

    // Split modal into sections
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Header
            Constraint::Length(6),  // Book context
            Constraint::Min(0),     // Conversation history
            Constraint::Length(3),  // Input area
            Constraint::Length(1),  // Help text
        ])
        .split(modal_area);

    render_header(frame, chunks[0], &chat_state.selected_provider, &styles);
    render_book_context(frame, chunks[1], &chat_state.book_context, &styles);
    render_conversation_history(frame, chunks[2], &chat_state.messages, chat_state.scroll_offset, &styles);
    render_input_area(frame, chunks[3], input_buffer, chat_state.is_processing, &styles);
    render_help_text(frame, chunks[4], &styles);
}

/// Render the modal header
fn render_header(frame: &mut Frame, area: Rect, provider: &crate::ai::AiProvider, styles: &Styles) {
    let header_text = Line::from(vec![
        Span::styled("🤖 ", styles.header),
        Span::styled("AI Reading Assistant", styles.header),
        Span::styled(" (", styles.footer_help),
        Span::styled(provider.name(), styles.emphasis),
        Span::styled(")", styles.footer_help),
    ]);

    let header = Paragraph::new(header_text)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(crate::ui::theme::Theme::default().accent_primary)),
        );

    frame.render_widget(header, area);
}

/// Render the book context panel
fn render_book_context(frame: &mut Frame, area: Rect, context: &crate::ai::BookContext, styles: &Styles) {
    let mut context_lines = vec![
        Line::from(vec![
            Span::styled("📖 ", styles.emphasis),
            Span::styled(&context.title, styles.h3),
        ]),
    ];

    // Add author if available
    if let Some(author) = &context.author {
        context_lines.push(Line::from(vec![
            Span::styled("Author: ", styles.footer_text),
            Span::styled(author, styles.normal),
        ]));
    }

    // Add chapter info
    let chapter_info = if let Some(chapter_title) = &context.chapter_title {
        format!("Chapter {}/{}: {}", 
            context.current_chapter + 1, 
            context.total_chapters,
            chapter_title)
    } else {
        format!("Chapter {}/{}", 
            context.current_chapter + 1, 
            context.total_chapters)
    };

    context_lines.push(Line::from(vec![
        Span::styled("Chapter: ", styles.footer_text),
        Span::styled(chapter_info, styles.emphasis),
        Span::styled(" (", styles.footer_help),
        Span::styled(context.progress_percentage(), styles.progress_complete),
        Span::styled(")", styles.footer_help),
    ]));

    // Add recent text if available
    if !context.recent_text.is_empty() {
        let recent_text = if context.recent_text.len() > 100 {
            format!("\"{}...\"", &context.recent_text[..100])
        } else {
            format!("\"{}\"", context.recent_text)
        };
        
        context_lines.push(Line::from(vec![
            Span::styled("Recent: ", styles.footer_text),
            Span::styled(recent_text, styles.dim),
        ]));
    }

    let context_widget = Paragraph::new(context_lines)
        .block(
            Block::default()
                .title("Reading Context")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(ratatui::style::Color::Rgb(80, 80, 80))),
        );

    frame.render_widget(context_widget, area);
}

/// Render the conversation history
fn render_conversation_history(
    frame: &mut Frame, 
    area: Rect, 
    messages: &[ChatMessage],
    scroll_offset: usize,
    styles: &Styles
) {
    let mut items: Vec<ListItem> = Vec::new();

    // Apply scroll offset
    let visible_messages = if messages.len() > area.height as usize {
        let start = messages.len().saturating_sub(area.height as usize + scroll_offset);
        let end = messages.len().saturating_sub(scroll_offset);
        &messages[start..end]
    } else {
        messages
    };

    for message in visible_messages {
        let (prefix, content_style) = match message.role {
            MessageRole::User => ("▶ ", styles.normal),
            MessageRole::Assistant => ("◀ ", styles.emphasis),
            MessageRole::System => ("ℹ ", styles.dim),
        };

        // Split long messages into multiple lines
        let content_lines: Vec<&str> = message.content.lines().collect();
        for (i, line) in content_lines.iter().enumerate() {
            if i > 0 {
                // Continuation line with indentation
                items.push(ListItem::new(Line::from(vec![
                    Span::styled("  ", styles.dim),
                    Span::styled(*line, content_style),
                ])));
            } else {
                // First line with prefix
                let mut line_spans = vec![Span::styled(prefix, content_style)];
                
                // Add timestamp if available (optional, for now skip)
                line_spans.push(Span::styled(*line, content_style));
                
                items.push(ListItem::new(Line::from(line_spans)));
            }
        }
    }

    // If no messages, show placeholder
    if items.is_empty() {
        items.push(ListItem::new(Line::from(vec![
            Span::styled("  ", styles.dim),
            Span::styled("No conversation yet. Ask a question to get started!", styles.dim),
        ])));
    }

    let conversation_list = List::new(items)
        .block(
            Block::default()
                .title("Conversation")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(ratatui::style::Color::Rgb(80, 80, 80))),
        );

    frame.render_widget(conversation_list, area);
}

/// Render the input area
fn render_input_area(frame: &mut Frame, area: Rect, input_buffer: &str, is_processing: bool, styles: &Styles) {
    let input_text = if is_processing {
        Line::from(vec![
            Span::styled("> ", styles.footer_help),
            Span::styled("Processing...", styles.dim),
        ])
    } else {
        let mut spans = vec![
            Span::styled("> ", styles.footer_help),
            Span::styled(input_buffer, styles.normal),
        ];
        
        // Add cursor
        spans.push(Span::styled("█", styles.cursor));
        
        Line::from(spans)
    };

    let input_widget = Paragraph::new(input_text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(ratatui::style::Color::Rgb(80, 80, 80))),
        );

    frame.render_widget(input_widget, area);
}

/// Render the help text at the bottom
fn render_help_text(frame: &mut Frame, area: Rect, styles: &Styles) {
    let help_text = Line::from(vec![
        Span::styled("Enter:", styles.footer_text),
        Span::styled(" send  ", styles.footer_help),
        Span::styled("c:", styles.footer_text),
        Span::styled(" clear  ", styles.footer_help),
        Span::styled("Tab:", styles.footer_text),
        Span::styled(" provider  ", styles.footer_help),
        Span::styled("↑/↓:", styles.footer_text),
        Span::styled(" scroll  ", styles.footer_help),
        Span::styled("Esc:", styles.footer_text),
        Span::styled(" close", styles.footer_help),
    ]);

    let help_widget = Paragraph::new(help_text).alignment(Alignment::Center);
    frame.render_widget(help_widget, area);
}

/// Render a dimmed backdrop behind the modal
fn render_backdrop(frame: &mut Frame, area: Rect, theme: &Theme) {
    let backdrop = Block::default().style(Style::default().bg(theme.background));
    frame.render_widget(backdrop, area);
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

#[cfg(test)]
mod tests {
    use super::*;
    

    #[test]
    fn test_centered_rect() {
        let area = Rect::new(0, 0, 100, 50);
        let centered = centered_rect(80, 80, area);
        
        assert_eq!(centered.x, 10);
        assert_eq!(centered.y, 5);
        assert_eq!(centered.width, 80);
        assert_eq!(centered.height, 40);
    }

    #[test]
    fn test_render_components() {
        // These tests would require a Frame instance, which is complex to mock
        // For now, we'll just test that the functions exist and can be called
        let theme = Theme::default();
        let styles = Styles::from_theme(&theme);
        
        // Test that styles are created successfully
        assert!(!styles.header.fg.is_none());
    }
}