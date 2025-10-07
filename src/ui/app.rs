// Main application state
use crate::formats::epub::{EpubReader, TocEntry};
use crate::{BookReader, ChapterContent};
use ratatui::text::Line;
use std::path::PathBuf;
use super::toc::TocView;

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

    /// Whether TOC modal is open
    pub toc_open: bool,

    /// TOC view state
    pub toc_view: TocView,

    /// Cached EPUB reader for TOC access (if applicable)
    epub_reader_path: Option<PathBuf>,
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

        let epub_path = if extension == "epub" {
            Some(path.clone())
        } else {
            None
        };

        let mut state = Self {
            reader,
            current_chapter: 0,
            scroll_offset: 0,
            current_content: Vec::new(),
            should_quit: false,
            file_path: path,
            toc_open: false,
            toc_view: TocView::new(),
            epub_reader_path: epub_path,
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
            file_path: path.clone(),
            toc_open: false,
            toc_view: TocView::new(),
            epub_reader_path: Some(path),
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

    /// Toggle TOC modal
    pub fn toggle_toc(&mut self) {
        self.toc_open = !self.toc_open;
        if self.toc_open {
            // Set TOC selection to current chapter when opening
            if let Some(toc) = self.get_toc_entries() {
                // Find the TOC entry that matches current chapter
                for (idx, entry) in toc.iter().enumerate() {
                    if entry.spine_index == self.current_chapter {
                        self.toc_view.set_selected(idx);
                        break;
                    }
                }
            }
        }
    }

    /// Close TOC modal
    pub fn close_toc(&mut self) {
        self.toc_open = false;
    }

    /// Navigate TOC down
    pub fn toc_next(&mut self) {
        if let Some(toc) = self.get_toc_entries() {
            self.toc_view.select_next(toc.len());
        }
    }

    /// Navigate TOC up
    pub fn toc_previous(&mut self) {
        self.toc_view.select_previous();
    }

    /// Jump to first TOC item
    pub fn toc_first(&mut self) {
        self.toc_view.select_first();
    }

    /// Jump to last TOC item
    pub fn toc_last(&mut self) {
        if let Some(toc) = self.get_toc_entries() {
            self.toc_view.select_last(toc.len());
        }
    }

    /// Page down in TOC
    pub fn toc_page_down(&mut self) {
        if let Some(toc) = self.get_toc_entries() {
            self.toc_view.page_down(toc.len(), 10);
        }
    }

    /// Page up in TOC
    pub fn toc_page_up(&mut self) {
        self.toc_view.page_up(10);
    }

    /// Jump to selected chapter from TOC
    pub fn jump_to_toc_selection(&mut self) -> crate::Result<()> {
        if let Some(toc) = self.get_toc_entries() {
            let selected_index = self.toc_view.selected_index();
            if let Some(entry) = toc.get(selected_index) {
                self.current_chapter = entry.spine_index;
                self.load_current_chapter()?;
                self.close_toc();
            }
        }
        Ok(())
    }

    /// Get TOC entries (if available for EPUB)
    pub fn get_toc_entries(&self) -> Option<Vec<TocEntry>> {
        if let Some(epub_path) = &self.epub_reader_path {
            // Reopen EPUB to access TOC
            if let Ok(epub_reader) = EpubReader::open(epub_path) {
                return Some(epub_reader.get_toc().to_vec());
            }
        }
        None
    }
}
