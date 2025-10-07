// AI module for context-aware reading assistant
pub mod providers;
pub mod chat;
pub mod context;

pub use providers::{AiProvider, detect_ai_providers};
pub use chat::{AiChatState, ChatMessage, MessageRole};
pub use context::{BookContext, build_context_prompt};



/// AI module configuration and settings
#[derive(Debug, Clone)]
pub struct AiConfig {
    pub max_context_messages: usize,
    pub max_context_length: usize,
    pub request_timeout_seconds: u64,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            max_context_messages: 12,
            max_context_length: 500,
            request_timeout_seconds: 30,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ai_config_default() {
        let config = AiConfig::default();
        assert_eq!(config.max_context_messages, 12);
        assert_eq!(config.max_context_length, 500);
        assert_eq!(config.request_timeout_seconds, 30);
    }
}