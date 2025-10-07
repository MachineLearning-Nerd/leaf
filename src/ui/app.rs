// Main application state
use crate::formats::epub::EpubReader;
use crate::{BookReader, ChapterContent};
use ratatui::text::Line;
use std::path::PathBuf;

/// Main application state
pub struct AppState {
    /// Current book being read
    pub reader: Box<dyn BookReader>,

    /// Current chapter index
    pub current_chapter: usize,

    /// Current scroll position within the chapter
    pub scroll_offset: usize,

    /// Rendered content of current chapter (can be plain strings or styled lines)
    pub current_content: Vec<Line<'static>>,

    /// Whether the application should quit
    pub should_quit: bool,

    /// Book file path
    pub file_path: PathBuf,
}

impl AppState {
    /// Create new application state from a book file (auto-detects format)
    pub fn from_file(path: PathBuf) -> crate::Result<Self> {
        // Detect format based on file extension
        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();

        let reader: Box<dyn BookReader> = match extension.as_str() {
            "epub" => Box::new(EpubReader::open(&path)?),
            _ => {
                return Err(crate::errors::BookError::UnsupportedFormat(format!(
                    "Unsupported file extension: .{} (only .epub supported currently)",
                    extension
                )))
            }
        };

        let mut state = Self {
            reader,
            current_chapter: 0,
            scroll_offset: 0,
            current_content: Vec::new(),
            should_quit: false,
            file_path: path,
        };

        // Load first chapter
        state.load_current_chapter()?;

        Ok(state)
    }

    /// Create new application state from an EPUB file
    pub fn from_epub(path: PathBuf) -> crate::Result<Self> {
        let reader = EpubReader::open(&path)?;
        let mut state = Self {
            reader: Box::new(reader),
            current_chapter: 0,
            scroll_offset: 0,
            current_content: Vec::new(),
            should_quit: false,
            file_path: path,
        };

        // Load first chapter
        state.load_current_chapter()?;

        Ok(state)
    }

    /// Load the current chapter content
    pub fn load_current_chapter(&mut self) -> crate::Result<()> {
        let content = self.reader.render_chapter(self.current_chapter)?;

        self.current_content = match content {
            ChapterContent::StyledText(lines) => lines,
            ChapterContent::Text(text) => {
                // Convert plain text to styled lines
                text.lines()
                    .map(|s| Line::from(s.to_string()))
                    .collect()
            }
            ChapterContent::Image(image_data) => {
                vec![Line::from(format!("[Image: {} bytes]", image_data.len()))]
            }
            ChapterContent::Mixed { text, .. } => {
                text.lines()
                    .map(|s| Line::from(s.to_string()))
                    .collect()
            }
        };

        // Reset scroll when loading new chapter
        self.scroll_offset = 0;

        Ok(())
    }

    /// Navigate to next chapter
    pub fn next_chapter(&mut self) -> crate::Result<()> {
        if self.current_chapter + 1 < self.reader.chapter_count() {
            self.current_chapter += 1;
            self.load_current_chapter()?;
        }
        Ok(())
    }

    /// Navigate to previous chapter
    pub fn prev_chapter(&mut self) -> crate::Result<()> {
        if self.current_chapter > 0 {
            self.current_chapter -= 1;
            self.load_current_chapter()?;
        }
        Ok(())
    }

    /// Scroll down by lines
    pub fn scroll_down(&mut self, lines: usize) {
        let max_scroll = self.current_content.len().saturating_sub(10);
        self.scroll_offset = (self.scroll_offset + lines).min(max_scroll);
    }

    /// Scroll up by lines
    pub fn scroll_up(&mut self, lines: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(lines);
    }

    /// Jump to first chapter
    pub fn first_chapter(&mut self) -> crate::Result<()> {
        self.current_chapter = 0;
        self.load_current_chapter()?;
        Ok(())
    }

    /// Jump to last chapter
    pub fn last_chapter(&mut self) -> crate::Result<()> {
        let last = self.reader.chapter_count().saturating_sub(1);
        self.current_chapter = last;
        self.load_current_chapter()?;
        Ok(())
    }

    /// Get metadata about current book
    pub fn metadata(&self) -> crate::Result<crate::Metadata> {
        self.reader.metadata()
    }

    /// Mark application to quit
    pub fn quit(&mut self) {
        self.should_quit = true;
    }
}
