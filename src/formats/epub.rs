// EPUB parser implementation
use crate::errors::BookError;
use crate::{BookReader, ChapterContent, Metadata, Result, SearchResult};
use crate::formats::html_parser::parse_html_to_styled_lines;
use crate::ui::theme::Theme;
use epub::doc::EpubDoc;
use unicode_normalization::UnicodeNormalization;
use std::path::Path;

/// Table of Contents entry
#[derive(Debug, Clone)]
pub struct TocEntry {
    pub title: String,
    pub spine_index: usize,
    pub level: usize,
}

/// EPUB format reader
pub struct EpubReader {
    doc: EpubDoc<std::io::BufReader<std::fs::File>>,
    chapter_titles: Vec<String>,
    toc_entries: Vec<TocEntry>,
    path: std::path::PathBuf,
}

impl EpubReader {
    /// Open an EPUB file from a path
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path_buf = path.as_ref().to_path_buf();
        let doc = EpubDoc::new(&path_buf)
            .map_err(|e| BookError::ParseError(format!("Failed to open EPUB: {}", e)))?;

        // Extract TOC entries from EPUB
        let toc_entries = Self::extract_toc_entries(&doc);

        // Extract chapter titles for simple access
        let chapter_titles = if toc_entries.is_empty() {
            Self::generate_generic_titles(doc.spine.len())
        } else {
            toc_entries.iter().map(|e| e.title.clone()).collect()
        };

        Ok(Self {
            doc,
            chapter_titles,
            toc_entries,
            path: path_buf,
        })
    }

    /// Extract table of contents from EPUB
    fn extract_toc_entries(doc: &EpubDoc<std::io::BufReader<std::fs::File>>) -> Vec<TocEntry> {
        let mut entries = Vec::new();

        // Process each top-level NavPoint recursively
        for nav_point in &doc.toc {
            Self::process_navpoint(doc, nav_point, 0, &mut entries);
        }

        // Filter out front matter and invalid entries
        entries.retain(|entry| !Self::is_front_matter(&entry.title));

        entries
    }

    /// Recursively process NavPoint and its children
    fn process_navpoint(
        doc: &EpubDoc<std::io::BufReader<std::fs::File>>,
        nav_point: &epub::doc::NavPoint,
        depth: usize,
        entries: &mut Vec<TocEntry>,
    ) {
        // Apply Unicode NFC normalization to chapter title
        let normalized_title: String = nav_point.label.nfc().collect();

        // Find the spine index for this NavPoint's content
        if let Some(spine_idx) = Self::find_spine_index(doc, &nav_point.content) {
            entries.push(TocEntry {
                title: normalized_title,
                spine_index: spine_idx,
                level: depth,
            });
        }

        // Process children recursively
        for child in &nav_point.children {
            Self::process_navpoint(doc, child, depth + 1, entries);
        }
    }

    /// Find spine index for a given content href
    fn find_spine_index(doc: &EpubDoc<std::io::BufReader<std::fs::File>>, content_path: &std::path::PathBuf) -> Option<usize> {
        // Convert PathBuf to string and remove fragment identifier
        let href_str = content_path.to_string_lossy();
        let clean_href = href_str.split('#').next().unwrap_or(&href_str);

        // Search through spine for matching resource
        for (index, spine_item) in doc.spine.iter().enumerate() {
            // Get the resource path from resources using the spine ID
            if let Some(resource) = doc.resources.get(&spine_item.idref) {
                // Extract resource path
                let resource_path = resource.0.to_string_lossy();

                // Match by filename (handle different path formats)
                if resource_path.ends_with(clean_href) ||
                   resource_path.contains(clean_href) ||
                   clean_href.ends_with(&resource_path.to_string()) ||
                   resource_path == clean_href {
                    return Some(index);
                }
            }
        }

        // Fallback: try direct comparison with spine IDs
        for (index, spine_item) in doc.spine.iter().enumerate() {
            if spine_item.idref == clean_href {
                return Some(index);
            }
        }

        None
    }

    /// Check if a TOC entry is front matter that should be filtered
    fn is_front_matter(title: &str) -> bool {
        let title_lower = title.to_lowercase();

        // Common front matter keywords
        let front_matter_keywords = [
            "title page",
            "copyright",
            "praise for",
            "also by",
            "contents",
            "table of contents",
            "dedication",
            "acknowledgement",
            "acknowledgment",
            "about the author",
            "publisher",
            "half title",
            "frontmatter",
        ];

        front_matter_keywords.iter().any(|keyword| title_lower.contains(keyword))
    }

    /// Generate generic chapter titles when TOC is unavailable
    fn generate_generic_titles(count: usize) -> Vec<String> {
        (1..=count).map(|i| format!("Chapter {}", i)).collect()
    }

    /// Get the table of contents entries
    pub fn get_toc(&self) -> &[TocEntry] {
        &self.toc_entries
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
