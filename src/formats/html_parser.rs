// Styled HTML parser for terminal display
use quick_xml::events::Event;
use quick_xml::Reader;
use ratatui::text::{Line, Span};
use ratatui::style::Style;
use unicode_normalization::UnicodeNormalization;
use crate::ui::theme::{Theme, Styles};

/// Parse HTML content and return styled lines for terminal display
pub fn parse_html_to_styled_lines(html: &str, theme: &Theme) -> Vec<Line<'static>> {
    let styles = Styles::from_theme(theme);
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut current_line_spans: Vec<Span<'static>> = Vec::new();
    let mut current_text = String::new();
    let mut current_style = styles.normal;

    // Style stack for nested elements
    let mut style_stack: Vec<Style> = vec![styles.normal];
    let mut in_heading = None; // Track heading level (1-6)
    let mut list_depth: usize = 0;
    let mut in_blockquote = false;
    let mut skip_content = false; // For script/style tags

    let mut reader = Reader::from_str(html);
    reader.trim_text(true);

    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let tag_name = String::from_utf8_lossy(e.name().as_ref()).to_lowercase();

                match tag_name.as_str() {
                    "h1" => {
                        flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);
                        in_heading = Some(1);
                        style_stack.push(styles.h1);
                        current_style = styles.h1;
                    }
                    "h2" => {
                        flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);
                        in_heading = Some(2);
                        style_stack.push(styles.h2);
                        current_style = styles.h2;
                    }
                    "h3" => {
                        flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);
                        in_heading = Some(3);
                        style_stack.push(styles.h3);
                        current_style = styles.h3;
                    }
                    "h4" | "h5" | "h6" => {
                        flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);
                        in_heading = Some(4);
                        style_stack.push(styles.h4);
                        current_style = styles.h4;
                    }
                    "p" => {
                        flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);
                    }
                    "strong" | "b" => {
                        if !current_text.is_empty() {
                            current_line_spans.push(Span::styled(current_text.clone(), current_style));
                            current_text.clear();
                        }
                        style_stack.push(styles.strong);
                        current_style = styles.strong;
                    }
                    "em" | "i" => {
                        if !current_text.is_empty() {
                            current_line_spans.push(Span::styled(current_text.clone(), current_style));
                            current_text.clear();
                        }
                        style_stack.push(styles.emphasis);
                        current_style = styles.emphasis;
                    }
                    "a" => {
                        if !current_text.is_empty() {
                            current_line_spans.push(Span::styled(current_text.clone(), current_style));
                            current_text.clear();
                        }
                        style_stack.push(styles.link);
                        current_style = styles.link;
                    }
                    "blockquote" => {
                        flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);
                        in_blockquote = true;
                        style_stack.push(styles.quote);
                        current_style = styles.quote;
                    }
                    "ul" | "ol" => {
                        flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);
                        list_depth += 1;
                    }
                    "li" => {
                        flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);
                        // Add bullet point with indentation
                        let indent = "  ".repeat(list_depth.saturating_sub(1));
                        current_line_spans.push(Span::styled(
                            format!("{}• ", indent),
                            styles.list_marker,
                        ));
                    }
                    "br" => {
                        flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);
                    }
                    "script" | "style" => {
                        skip_content = true;
                    }
                    _ => {}
                }
            }

            Ok(Event::End(e)) => {
                let tag_name = String::from_utf8_lossy(e.name().as_ref()).to_lowercase();

                match tag_name.as_str() {
                    "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                        flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);
                        // Add extra space after headings
                        lines.push(Line::from(""));
                        in_heading = None;
                        style_stack.pop();
                        current_style = *style_stack.last().unwrap_or(&styles.normal);
                    }
                    "p" => {
                        flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);
                        // Add space after paragraph
                        lines.push(Line::from(""));
                    }
                    "strong" | "b" | "em" | "i" | "a" => {
                        if !current_text.is_empty() {
                            current_line_spans.push(Span::styled(current_text.clone(), current_style));
                            current_text.clear();
                        }
                        style_stack.pop();
                        current_style = *style_stack.last().unwrap_or(&styles.normal);
                    }
                    "blockquote" => {
                        flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);
                        lines.push(Line::from(""));
                        in_blockquote = false;
                        style_stack.pop();
                        current_style = *style_stack.last().unwrap_or(&styles.normal);
                    }
                    "ul" | "ol" => {
                        flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);
                        list_depth = list_depth.saturating_sub(1);
                        if list_depth == 0 {
                            lines.push(Line::from(""));
                        }
                    }
                    "li" => {
                        flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);
                    }
                    "script" | "style" => {
                        skip_content = false;
                    }
                    _ => {}
                }
            }

            Ok(Event::Text(e)) => {
                if !skip_content {
                    let text = e.unescape().unwrap_or_default();
                    let text = text.trim();
                    if !text.is_empty() {
                        // Apply Unicode NFC normalization for consistent character rendering
                        // Converts combining diacritics to precomposed forms (e.g., T + ̣ → Ṭ)
                        let normalized: String = text.nfc().collect();

                        if !current_text.is_empty() && !current_text.ends_with(' ') {
                            current_text.push(' ');
                        }
                        current_text.push_str(&normalized);
                    }
                }
            }

            Ok(Event::Eof) => break,

            Err(e) => {
                eprintln!("Error parsing HTML at position {}: {:?}", reader.buffer_position(), e);
                break;
            }

            _ => {}
        }

        buf.clear();
    }

    // Flush any remaining content
    flush_current_line(&mut lines, &mut current_line_spans, &mut current_text, current_style);

    // If no lines were generated, return a message
    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "No content available",
            styles.dim,
        )));
    }

    lines
}

/// Helper function to flush current line to the lines vec
fn flush_current_line(
    lines: &mut Vec<Line<'static>>,
    current_line_spans: &mut Vec<Span<'static>>,
    current_text: &mut String,
    current_style: Style,
) {
    // Add any remaining text to spans
    if !current_text.is_empty() {
        current_line_spans.push(Span::styled(current_text.clone(), current_style));
        current_text.clear();
    }

    // If we have spans, create a line from them
    if !current_line_spans.is_empty() {
        let line = Line::from(current_line_spans.clone());
        lines.push(line);
        current_line_spans.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_html() {
        let theme = Theme::default();
        let html = "<h1>Title</h1><p>Some text</p>";
        let lines = parse_html_to_styled_lines(html, &theme);
        assert!(!lines.is_empty());
    }

    #[test]
    fn test_parse_with_emphasis() {
        let theme = Theme::default();
        let html = "<p>Normal <strong>bold</strong> and <em>italic</em> text</p>";
        let lines = parse_html_to_styled_lines(html, &theme);
        assert!(!lines.is_empty());
    }

    #[test]
    fn test_parse_list() {
        let theme = Theme::default();
        let html = "<ul><li>Item 1</li><li>Item 2</li></ul>";
        let lines = parse_html_to_styled_lines(html, &theme);
        assert!(!lines.is_empty());
    }
}
