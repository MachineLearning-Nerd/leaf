pub mod errors;

pub mod formats;
pub mod renderer;
pub mod ui;
pub mod cache;
pub mod ai;

use errors::BookError;

/// Result type alias for Book operations
pub type Result<T> = std::result::Result<T, BookError>;

/// Metadata about an ebook
#[derive(Debug, Clone)]
pub struct Metadata {
    pub title: String,
    pub author: Option<String>,
    pub publisher: Option<String>,
    pub language: Option<String>,
    pub isbn: Option<String>,
    pub chapter_count: usize,
}

/// Search result containing chapter index and context
#[derive(Debug, Clone)]
pub struct SearchResult {
    pub chapter_index: usize,
    pub position: usize,
    pub context: String,
}

/// Content of a chapter/page - can be text, image, or mixed
#[derive(Debug)]
pub enum ChapterContent {
    /// Plain text content
    Text(String),

    /// Styled text with terminal formatting (from HTML)
    /// Contains ratatui Lines with styling applied
    StyledText(Vec<ratatui::text::Line<'static>>),

    /// Image data (raw bytes)
    Image(Vec<u8>),

    /// Mixed content with text and embedded images
    /// Images are stored as (position_in_text, image_data)
    Mixed {
        text: String,
        images: Vec<(usize, Vec<u8>)>,
    },
}

/// Common trait for all ebook format readers
pub trait BookReader {
    /// Get metadata about the book
    fn metadata(&self) -> Result<Metadata>;

    /// Get the total number of chapters/pages
    fn chapter_count(&self) -> usize;

    /// Render a specific chapter by index (0-based)
    fn render_chapter(&self, index: usize) -> Result<ChapterContent>;

    /// Search for a query string across all chapters
    fn search(&self, query: &str) -> Result<Vec<SearchResult>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metadata_creation() {
        let meta = Metadata {
            title: "Test Book".to_string(),
            author: Some("Test Author".to_string()),
            publisher: None,
            language: Some("en".to_string()),
            isbn: None,
            chapter_count: 10,
        };

        assert_eq!(meta.title, "Test Book");
        assert_eq!(meta.chapter_count, 10);
    }

    #[test]
    fn test_chapter_content_variants() {
        let text_content = ChapterContent::Text("Hello".to_string());
        let image_content = ChapterContent::Image(vec![0, 1, 2, 3]);
        let mixed_content = ChapterContent::Mixed {
            text: "Text with image".to_string(),
            images: vec![(5, vec![0, 1, 2])],
        };

        match text_content {
            ChapterContent::Text(_) => (),
            _ => panic!("Expected Text variant"),
        }

        match image_content {
            ChapterContent::Image(_) => (),
            _ => panic!("Expected Image variant"),
        }

        match mixed_content {
            ChapterContent::Mixed { .. } => (),
            _ => panic!("Expected Mixed variant"),
        }
    }
}
