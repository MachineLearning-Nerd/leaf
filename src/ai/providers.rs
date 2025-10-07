// AI provider detection and CLI wrapper integration
use std::path::PathBuf;

use crate::Result;

/// Available AI providers
#[derive(Debug, Clone)]
pub enum AiProvider {
    ClaudeCli(PathBuf),
    GeminiCli(PathBuf),
    Ollama(PathBuf),
    None,
}

impl AiProvider {
    /// Get the display name of the provider
    pub fn name(&self) -> &'static str {
        match self {
            AiProvider::ClaudeCli(_) => "Claude CLI",
            AiProvider::GeminiCli(_) => "Gemini CLI", 
            AiProvider::Ollama(_) => "Ollama",
            AiProvider::None => "None",
        }
    }

    /// Check if this provider is available
    pub fn is_available(&self) -> bool {
        !matches!(self, AiProvider::None)
    }

    /// Ask a question using this provider
    pub async fn ask_question(&self, prompt: &str) -> Result<String> {
        match self {
            AiProvider::ClaudeCli(path) => self.ask_claude(path, prompt).await,
            AiProvider::GeminiCli(path) => self.ask_gemini(path, prompt).await,
            AiProvider::Ollama(path) => self.ask_ollama(path, prompt).await,
            AiProvider::None => Err(crate::errors::BookError::AiError(
                "No AI provider available".to_string()
            )),
        }
    }

    /// Ask Claude CLI
    async fn ask_claude(&self, cli_path: &PathBuf, prompt: &str) -> Result<String> {
        let output = tokio::process::Command::new(cli_path)
            .arg(prompt)
            .output()
            .await
            .map_err(|e| crate::errors::BookError::AiError(
                format!("Failed to execute Claude CLI: {}", e)
            ))?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(crate::errors::BookError::AiError(
                format!("Claude CLI error: {}", stderr)
            ))
        }
    }

    /// Ask Gemini CLI
    async fn ask_gemini(&self, cli_path: &PathBuf, prompt: &str) -> Result<String> {
        let output = tokio::process::Command::new(cli_path)
            .args(["ask", prompt])
            .output()
            .await
            .map_err(|e| crate::errors::BookError::AiError(
                format!("Failed to execute Gemini CLI: {}", e)
            ))?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(crate::errors::BookError::AiError(
                format!("Gemini CLI error: {}", stderr)
            ))
        }
    }

    /// Ask Ollama (local models)
    async fn ask_ollama(&self, cli_path: &PathBuf, prompt: &str) -> Result<String> {
        // First check if Ollama is running and has a model
        let list_output = tokio::process::Command::new(cli_path)
            .args(["list"])
            .output()
            .await
            .map_err(|e| crate::errors::BookError::AiError(
                format!("Failed to list Ollama models: {}", e)
            ))?;

        if !list_output.status.success() {
            return Err(crate::errors::BookError::AiError(
                "Ollama is not running or no models available".to_string()
            ));
        }

        // Use default model (llama2 or first available)
        let output = tokio::process::Command::new(cli_path)
            .args(["run", "llama2", prompt])
            .output()
            .await
            .map_err(|e| crate::errors::BookError::AiError(
                format!("Failed to execute Ollama: {}", e)
            ))?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(crate::errors::BookError::AiError(
                format!("Ollama error: {}", stderr)
            ))
        }
    }
}

/// Detect available AI providers on the system
pub fn detect_ai_providers() -> Vec<AiProvider> {
    let mut providers = Vec::new();
    
    // Check for Claude CLI
    if let Ok(path) = which::which("claude") {
        providers.push(AiProvider::ClaudeCli(path));
    }
    
    // Check for Gemini CLI
    if let Ok(path) = which::which("gemini") {
        providers.push(AiProvider::GeminiCli(path));
    }
    
    // Check for Ollama (local models)
    if let Ok(path) = which::which("ollama") {
        providers.push(AiProvider::Ollama(path));
    }
    
    // Always add None as fallback
    if providers.is_empty() {
        providers.push(AiProvider::None);
    }
    
    providers
}

/// Test if a specific provider is working
pub async fn test_provider(provider: &AiProvider) -> Result<bool> {
    match provider {
        AiProvider::None => Ok(false),
        _ => {
            match provider.ask_question("Say 'hello'").await {
                Ok(response) => Ok(response.to_lowercase().contains("hello")),
                Err(_) => Ok(false),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ai_provider_names() {
        let claude = AiProvider::ClaudeCli(PathBuf::from("/usr/bin/claude"));
        assert_eq!(claude.name(), "Claude CLI");
        
        let gemini = AiProvider::GeminiCli(PathBuf::from("/usr/bin/gemini"));
        assert_eq!(gemini.name(), "Gemini CLI");
        
        let ollama = AiProvider::Ollama(PathBuf::from("/usr/bin/ollama"));
        assert_eq!(ollama.name(), "Ollama");
        
        let none = AiProvider::None;
        assert_eq!(none.name(), "None");
    }

    #[test]
    fn test_provider_availability() {
        let claude = AiProvider::ClaudeCli(PathBuf::from("/usr/bin/claude"));
        assert!(claude.is_available());
        
        let none = AiProvider::None;
        assert!(!none.is_available());
    }

    #[test]
    fn test_detect_ai_providers() {
        let providers = detect_ai_providers();
        // Should at least contain None as fallback
        assert!(!providers.is_empty());
    }
}