// Book context management and prompt building
use crate::ai::ChatMessage;

/// Book reading context for AI prompts
#[derive(Debug, Clone, Default)]
pub struct BookContext {
    pub title: String,
    pub author: Option<String>,
    pub current_chapter: usize,
    pub total_chapters: usize,
    pub recent_text: String,        // Current paragraph + context
    pub chapter_title: Option<String>,
    pub reading_progress: f32,      // 0.0 to 1.0
}

impl BookContext {
    /// Create a new book context
    pub fn new(
        title: String,
        author: Option<String>,
        current_chapter: usize,
        total_chapters: usize,
    ) -> Self {
        Self {
            title,
            author,
            current_chapter,
            total_chapters,
            recent_text: String::new(),
            chapter_title: None,
            reading_progress: 0.0,
        }
    }

    /// Update the reading progress
    pub fn update_progress(&mut self, progress: f32) {
        self.reading_progress = progress.clamp(0.0, 1.0);
    }

    /// Set the recent text context
    pub fn set_recent_text(&mut self, text: String) {
        // Limit context length to prevent overly long prompts
        self.recent_text = text.chars().take(500).collect();
    }

    /// Set the chapter title
    pub fn set_chapter_title(&mut self, title: Option<String>) {
        self.chapter_title = title;
    }

    /// Get progress as percentage string
    pub fn progress_percentage(&self) -> String {
        format!("{:.1}%", self.reading_progress * 100.0)
    }

    /// Check if context is valid
    pub fn is_valid(&self) -> bool {
        !self.title.is_empty() && self.total_chapters > 0
    }
}

/// Build a context-aware prompt for the AI
pub fn build_context_prompt(
    book_context: &BookContext,
    chat_history: &[ChatMessage],
    user_question: &str,
) -> String {
    let mut prompt = String::new();
    
    // System context
    prompt.push_str(&format!(
        "You are an AI reading assistant helping with the book \"{}\"", 
        book_context.title
    ));
    
    if let Some(author) = &book_context.author {
        prompt.push_str(&format!(" by {}", author));
    }
    prompt.push_str(".\n\n");
    
    // Reading context
    prompt.push_str("Current Reading Context:\n");
    prompt.push_str(&format!("- Chapter: {}/{}\n", 
        book_context.current_chapter + 1, 
        book_context.total_chapters));
    
    if let Some(chapter_title) = &book_context.chapter_title {
        prompt.push_str(&format!("- Chapter Title: {}\n", chapter_title));
    }
    
    prompt.push_str(&format!("- Reading Progress: {}\n", 
        book_context.progress_percentage()));
    
    if !book_context.recent_text.is_empty() {
        prompt.push_str(&format!("- Recent Text: \"{}\"\n", 
            book_context.recent_text));
    }
    
    prompt.push_str("\n");
    
    // Conversation history (last 6-8 messages, excluding system messages)
    if !chat_history.is_empty() {
        prompt.push_str("Previous Conversation:\n");
        let recent_messages: Vec<&ChatMessage> = chat_history
            .iter()
            .rev()
            .take(8)
            .filter(|msg| !matches!(msg.role, crate::ai::MessageRole::System))
            .collect::<Vec<_>>()
            .iter()
            .rev()
            .cloned()
            .collect();
            
        for message in recent_messages {
            match message.role {
                crate::ai::MessageRole::User => {
                    prompt.push_str(&format!("User: {}\n", message.content));
                }
                crate::ai::MessageRole::Assistant => {
                    prompt.push_str(&format!("Assistant: {}\n", message.content));
                }
                crate::ai::MessageRole::System => {
                    // Skip system messages in conversation history
                }
            }
        }
        prompt.push_str("\n");
    }
    
    // User question
    prompt.push_str(&format!("User Question: {}\n\n", user_question));
    
    prompt.push_str(
        "Please provide a helpful response that considers the book's context. \
        If referring to specific text, quote relevant passages. \
        Keep responses concise but informative."
    );
    
    prompt
}

/// Extract recent text from book content for context
pub fn extract_recent_text(
    content_lines: &[ratatui::text::Line<'static>],
    scroll_offset: usize,
    context_lines: usize,
) -> String {
    let start_line = scroll_offset.saturating_sub(context_lines / 2);
    let end_line = (scroll_offset + context_lines).min(content_lines.len());
    
    if start_line >= end_line {
        return String::new();
    }
    
        content_lines[start_line..end_line]
        .iter()
        .map(|line| {
            // Convert ratatui Line back to string
            line.spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(500) // Limit context length
        .collect()
}

/// Calculate reading progress based on chapter and scroll position
pub fn calculate_reading_progress(
    current_chapter: usize,
    total_chapters: usize,
    scroll_offset: usize,
    lines_in_chapter: usize,
) -> f32 {
    if total_chapters == 0 {
        return 0.0;
    }
    
    let chapter_progress = current_chapter as f32 / total_chapters as f32;
    let scroll_progress = if lines_in_chapter > 0 {
        scroll_offset as f32 / lines_in_chapter as f32
    } else {
        0.0
    };
    
    (chapter_progress + (scroll_progress / total_chapters as f32)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::ChatMessage;

    #[test]
    fn test_book_context() {
        let mut context = BookContext::new(
            "Test Book".to_string(),
            Some("Test Author".to_string()),
            2,
            10,
        );
        
        assert_eq!(context.title, "Test Book");
        assert_eq!(context.author, Some("Test Author".to_string()));
        assert_eq!(context.current_chapter, 2);
        assert_eq!(context.total_chapters, 10);
        assert!(context.is_valid());
        
        context.update_progress(0.75);
        assert_eq!(context.progress_percentage(), "75.0%");
        
        context.set_recent_text("This is some recent text from the book.".to_string());
        assert!(!context.recent_text.is_empty());
    }

    #[test]
    fn test_build_context_prompt() {
        let mut context = BookContext::new(
            "The Great Gatsby".to_string(),
            Some("F. Scott Fitzgerald".to_string()),
            5,
            10,
        );
        context.set_chapter_title(Some("Chapter 5".to_string()));
        context.update_progress(0.5);
        context.set_recent_text("In my younger and more vulnerable years...".to_string());
        
        let chat_history = vec![
            ChatMessage::user("What is this book about?".to_string(), None, None),
            ChatMessage::assistant("It's about the American Dream...".to_string()),
        ];
        
        let prompt = build_context_prompt(&context, &chat_history, "Who is Gatsby?");
        
        assert!(prompt.contains("The Great Gatsby"));
        assert!(prompt.contains("F. Scott Fitzgerald"));
        assert!(prompt.contains("Chapter 5"));
        assert!(prompt.contains("50.0%"));
        assert!(prompt.contains("In my younger and more vulnerable years"));
        assert!(prompt.contains("What is this book about?"));
        assert!(prompt.contains("Who is Gatsby?"));
    }

    #[test]
    fn test_extract_recent_text() {
        use ratatui::text::Line;
        
        let content = vec![
            Line::from("First line of text"),
            Line::from("Second line of text"),
            Line::from("Third line of text"),
            Line::from("Fourth line of text"),
            Line::from("Fifth line of text"),
        ];
        
        let recent = extract_recent_text(&content, 2, 3);
        assert!(recent.contains("Second line"));
        assert!(recent.contains("Third line"));
        assert!(recent.contains("Fourth line"));
    }

    #[test]
    fn test_calculate_reading_progress() {
        // Halfway through chapter 3 of 10 chapters
        let progress = calculate_reading_progress(2, 10, 50, 100);
        assert_eq!(progress, 0.25); // 0.2 (chapter) + 0.05 (scroll)
        
        // End of book
        let progress = calculate_reading_progress(9, 10, 100, 100);
        assert_eq!(progress, 1.0);
        
        // Beginning of book
        let progress = calculate_reading_progress(0, 10, 0, 100);
        assert_eq!(progress, 0.0);
    }

    #[test]
    fn test_empty_book_context() {
        let context = BookContext::default();
        assert!(!context.is_valid());
        assert_eq!(context.progress_percentage(), "0.0%");
    }
}