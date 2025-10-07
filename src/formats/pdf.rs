// PDF parser - To be implemented in Phase 5

use crate::{BookReader, ChapterContent, Metadata, Result, SearchResult};

pub struct PdfReader {
    // TODO: Implement in Phase 5
}

impl BookReader for PdfReader {
    fn metadata(&self) -> Result<Metadata> {
        unimplemented!("PDF reader will be implemented in Phase 5")
    }

    fn chapter_count(&self) -> usize {
        unimplemented!("PDF reader will be implemented in Phase 5")
    }

    fn render_chapter(&self, _index: usize) -> Result<ChapterContent> {
        unimplemented!("PDF reader will be implemented in Phase 5")
    }

    fn search(&self, _query: &str) -> Result<Vec<SearchResult>> {
        unimplemented!("PDF reader will be implemented in Phase 5")
    }
}
