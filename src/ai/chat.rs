// AI chat state and message management
use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};

/// Role of a chat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageRole {
    User,
    Assistant,
    System, // For context injection
}

/// A single chat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: MessageRole,
    pub content: String,
    pub timestamp: u64, // Unix timestamp in seconds
    pub context_snippet: Option<String>, // What book text was referenced
    pub chapter_index: Option<usize>,    // Where in the book this was asked
}

impl ChatMessage {
    /// Create a new user message
    pub fn user(content: String, context_snippet: Option<String>, chapter_index: Option<usize>) -> Self {
        Self {
            role: MessageRole::User,
            content,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            context_snippet,
            chapter_index,
        }
    }

    /// Create a new assistant message
    pub fn assistant(content: String) -> Self {
        Self {
            role: MessageRole::Assistant,
            content,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            context_snippet: None,
            chapter_index: None,
        }
    }

    /// Create a new system message
    pub fn system(content: String) -> Self {
        Self {
            role: MessageRole::System,
            content,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            context_snippet: None,
            chapter_index: None,
        }
    }

    /// Get a formatted prefix for display
    pub fn display_prefix(&self) -> &'static str {
        match self.role {
            MessageRole::User => "▶ ",
            MessageRole::Assistant => "◀ ",
            MessageRole::System => "ℹ ",
        }
    }

    /// Check if this message is from the user
    pub fn is_user(&self) -> bool {
        matches!(self.role, MessageRole::User)
    }

    /// Check if this message is from the assistant
    pub fn is_assistant(&self) -> bool {
        matches!(self.role, MessageRole::Assistant)
    }
}

/// AI chat state management
#[derive(Debug, Clone)]
pub struct AiChatState {
    pub messages: Vec<ChatMessage>,
    pub context_window: usize,     // Keep last N messages
    pub book_context: super::BookContext,
    pub input_buffer: String,
    pub is_processing: bool,
    pub selected_provider: super::AiProvider,
    pub scroll_offset: usize,      // For chat history scrolling
}

impl AiChatState {
    /// Create a new AI chat state
    pub fn new(provider: super::AiProvider) -> Self {
        Self {
            messages: Vec::new(),
            context_window: 12,     // Keep last 12 messages
            book_context: super::BookContext::default(),
            input_buffer: String::new(),
            is_processing: false,
            selected_provider: provider,
            scroll_offset: 0,
        }
    }

    /// Add a message to the conversation
    pub fn add_message(&mut self, message: ChatMessage) {
        self.messages.push(message);
        
        // Maintain context window
        if self.messages.len() > self.context_window {
            let excess = self.messages.len() - self.context_window;
            self.messages.drain(0..excess);
        }
    }

    /// Clear the entire conversation
    pub fn clear_conversation(&mut self) {
        self.messages.clear();
        self.scroll_offset = 0;
    }

    /// Get recent messages for context
    pub fn get_recent_messages(&self, count: usize) -> &[ChatMessage] {
        let start = self.messages.len().saturating_sub(count);
        &self.messages[start..]
    }

    /// Get all messages for context (excluding system messages)
    pub fn get_context_messages(&self) -> Vec<&ChatMessage> {
        self.messages
            .iter()
            .filter(|msg| !matches!(msg.role, MessageRole::System))
            .collect()
    }

    /// Add text to input buffer
    pub fn add_input_char(&mut self, c: char) {
        self.input_buffer.push(c);
    }

    /// Remove last character from input buffer
    pub fn remove_input_char(&mut self) {
        self.input_buffer.pop();
    }

    /// Clear input buffer
    pub fn clear_input(&mut self) {
        self.input_buffer.clear();
    }

    /// Check if input buffer is empty
    pub fn input_is_empty(&self) -> bool {
        self.input_buffer.trim().is_empty()
    }

    /// Set processing state
    pub fn set_processing(&mut self, processing: bool) {
        self.is_processing = processing;
    }

    /// Scroll chat history up
    pub fn scroll_up(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_sub(1);
    }

    /// Scroll chat history down
    pub fn scroll_down(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_add(1);
    }

    /// Reset scroll position
    pub fn reset_scroll(&mut self) {
        self.scroll_offset = 0;
    }

    /// Get conversation statistics
    pub fn get_stats(&self) -> ConversationStats {
        let user_messages = self.messages.iter().filter(|msg| msg.is_user()).count();
        let assistant_messages = self.messages.iter().filter(|msg| msg.is_assistant()).count();
        
        ConversationStats {
            total_messages: self.messages.len(),
            user_messages,
            assistant_messages,
            current_provider: self.selected_provider.name(),
        }
    }
}

/// Conversation statistics
#[derive(Debug, Clone)]
pub struct ConversationStats {
    pub total_messages: usize,
    pub user_messages: usize,
    pub assistant_messages: usize,
    pub current_provider: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::AiProvider;

    #[test]
    fn test_chat_message_creation() {
        let user_msg = ChatMessage::user(
            "Hello".to_string(),
            Some("context".to_string()),
            Some(1)
        );
        assert!(user_msg.is_user());
        assert_eq!(user_msg.display_prefix(), "▶ ");

        let assistant_msg = ChatMessage::assistant("Hi there!".to_string());
        assert!(assistant_msg.is_assistant());
        assert_eq!(assistant_msg.display_prefix(), "◀ ");

        let system_msg = ChatMessage::system("System message".to_string());
        assert_eq!(system_msg.display_prefix(), "ℹ ");
    }

    #[test]
    fn test_ai_chat_state() {
        let mut state = AiChatState::new(AiProvider::None);
        
        // Test adding messages
        let msg1 = ChatMessage::user("Hello".to_string(), None, None);
        let msg2 = ChatMessage::assistant("Hi!".to_string());
        
        state.add_message(msg1);
        state.add_message(msg2);
        
        assert_eq!(state.messages.len(), 2);
        assert_eq!(state.get_recent_messages(1).len(), 1);
        
        // Test input buffer
        state.add_input_char('H');
        state.add_input_char('i');
        assert_eq!(state.input_buffer, "Hi");
        
        state.remove_input_char();
        assert_eq!(state.input_buffer, "H");
        
        state.clear_input();
        assert!(state.input_is_empty());
    }

    #[test]
    fn test_context_window() {
        let mut state = AiChatState::new(AiProvider::None);
        state.context_window = 3; // Small window for testing
        
        // Add 5 messages
        for i in 0..5 {
            let msg = ChatMessage::user(format!("Message {}", i), None, None);
            state.add_message(msg);
        }
        
        // Should only keep last 3 messages
        assert_eq!(state.messages.len(), 3);
        assert_eq!(state.messages[0].content, "Message 2");
        assert_eq!(state.messages[2].content, "Message 4");
    }

    #[test]
    fn test_conversation_stats() {
        let mut state = AiChatState::new(AiProvider::None);
        
        state.add_message(ChatMessage::user("Question".to_string(), None, None));
        state.add_message(ChatMessage::assistant("Answer".to_string()));
        state.add_message(ChatMessage::user("Another question".to_string(), None, None));
        
        let stats = state.get_stats();
        assert_eq!(stats.total_messages, 3);
        assert_eq!(stats.user_messages, 2);
        assert_eq!(stats.assistant_messages, 1);
        assert_eq!(stats.current_provider, "None");
    }
}