// EPUB parser implementation
use crate::errors::BookError;
use crate::{BookReader, ChapterContent, Metadata, Result, SearchResult};
use crate::formats::html_parser::parse_html_to_styled_lines;
use crate::ui::theme::Theme;
use epub::doc::EpubDoc;
use std::path::Path;

/// EPUB format reader
pub struct EpubReader {
    doc: EpubDoc<std::io::BufReader<std::fs::File>>,
    chapter_titles: Vec<String>,
    path: std::path::PathBuf,
}

impl EpubReader {
    /// Open an EPUB file from a path
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path_buf = path.as_ref().to_path_buf();
        let doc = EpubDoc::new(&path_buf)
            .map_err(|e| BookError::ParseError(format!("Failed to open EPUB: {}", e)))?;

        // Extract chapter titles from spine
        let chapter_titles = Self::extract_chapter_titles(&doc);

        Ok(Self {
            doc,
            chapter_titles,
            path: path_buf,
        })
    }

    /// Extract chapter titles from the EPUB spine
    fn extract_chapter_titles(doc: &EpubDoc<std::io::BufReader<std::fs::File>>) -> Vec<String> {
        let spine = doc.spine.clone();
        spine
            .iter()
            .enumerate()
            .map(|(i, _)| format!("Chapter {}", i + 1))
            .collect()
    }

    /// Convert HTML content to styled lines for terminal display
    fn html_to_styled_lines(html: &str) -> Vec<ratatui::text::Line<'static>> {
        let theme = Theme::default();
        parse_html_to_styled_lines(html, &theme)
    }
}

impl BookReader for EpubReader {
    fn metadata(&self) -> Result<Metadata> {
        let title = self
            .doc
            .mdata("title")
            .unwrap_or_else(|| "Unknown Title".to_string());

        let author = self.doc.mdata("creator");
        let publisher = self.doc.mdata("publisher");
        let language = self.doc.mdata("language");
        let isbn = self.doc.mdata("identifier");

        Ok(Metadata {
            title,
            author,
            publisher,
            language,
            isbn,
            chapter_count: self.chapter_titles.len(),
        })
    }

    fn chapter_count(&self) -> usize {
        self.chapter_titles.len()
    }

    fn render_chapter(&self, index: usize) -> Result<ChapterContent> {
        if index >= self.chapter_titles.len() {
            return Err(BookError::InvalidIndex(index));
        }

        // Clone doc to avoid mutable borrow issues
        // Note: This is not ideal but epub crate requires mutable access
        // In future, we might need to refactor with interior mutability (RefCell/Mutex)
        let mut doc = EpubDoc::new(&self.path)
            .map_err(|e| BookError::ParseError(format!("Failed to reopen EPUB: {}", e)))?;

        // Navigate to the specific chapter
        // set_current_page returns bool indicating success
        if !doc.set_current_page(index) {
            return Err(BookError::ParseError(format!(
                "Failed to navigate to chapter {}",
                index
            )));
        }

        // Get the current page content
        // get_current_str returns Option<(String, String)> where first is content, second is mime
        let content = doc
            .get_current_str()
            .ok_or_else(|| BookError::ParseError(format!("Failed to read chapter {}", index)))?;

        // Convert HTML to styled lines with colors and formatting
        let styled_lines = Self::html_to_styled_lines(&content.0);

        Ok(ChapterContent::StyledText(styled_lines))
    }

    fn search(&self, query: &str) -> Result<Vec<SearchResult>> {
        let mut results = Vec::new();
        let query_lower = query.to_lowercase();

        // Search through all chapters
        for (index, _title) in self.chapter_titles.iter().enumerate() {
            // Render the chapter to get its text content
            match self.render_chapter(index) {
                Ok(ChapterContent::StyledText(lines)) => {
                    // Convert styled lines to plain text for searching
                    let text: String = lines.iter()
                        .map(|line| {
                            line.spans.iter()
                                .map(|span| span.content.as_ref())
                                .collect::<String>()
                        })
                        .collect::<Vec<String>>()
                        .join("\n");

                    let text_lower = text.to_lowercase();

                    // Find all occurrences of the query
                    let mut position = 0;
                    while let Some(pos) = text_lower[position..].find(&query_lower) {
                        let absolute_pos = position + pos;

                        // Extract context (50 chars before and after)
                        let context_start = absolute_pos.saturating_sub(50);
                        let context_end = (absolute_pos + query.len() + 50).min(text.len());
                        let context = text[context_start..context_end].to_string();

                        results.push(SearchResult {
                            chapter_index: index,
                            position: absolute_pos,
                            context,
                        });

                        position = absolute_pos + query.len();
                    }
                }
                Ok(ChapterContent::Text(text)) => {
                    // Fallback for plain text
                    let text_lower = text.to_lowercase();
                    let mut position = 0;
                    while let Some(pos) = text_lower[position..].find(&query_lower) {
                        let absolute_pos = position + pos;
                        let context_start = absolute_pos.saturating_sub(50);
                        let context_end = (absolute_pos + query.len() + 50).min(text.len());
                        let context = text[context_start..context_end].to_string();

                        results.push(SearchResult {
                            chapter_index: index,
                            position: absolute_pos,
                            context,
                        });

                        position = absolute_pos + query.len();
                    }
                }
                _ => {}
            }
        }

        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_html_to_styled_lines() {
        let html = "<h1>Chapter 1</h1><p>This is a paragraph.</p>";
        let lines = EpubReader::html_to_styled_lines(html);
        assert!(!lines.is_empty());
        // Lines contain styled spans, so we can't directly check text
        // but we know it parsed successfully
    }

    // Note: Full integration tests with actual EPUB files
    // will be added in tests/fixtures/ directory
}
