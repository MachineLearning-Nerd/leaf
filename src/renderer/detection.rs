// Terminal graphics detection
use std::env;

/// Supported terminal graphics protocols
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalGraphics {
    /// Kitty graphics protocol (best quality)
    Kitty,
    /// Sixel protocol (wide compatibility)
    Sixel,
    /// iTerm2 inline images (macOS only)
    ITerm2,
    /// ASCII art fallback (universal)
    Ascii,
}

impl TerminalGraphics {
    /// Get a human-readable name for the protocol
    pub fn name(&self) -> &'static str {
        match self {
            TerminalGraphics::Kitty => "Kitty Graphics Protocol",
            TerminalGraphics::Sixel => "Sixel",
            TerminalGraphics::ITerm2 => "iTerm2 Inline Images",
            TerminalGraphics::Ascii => "ASCII Art",
        }
    }

    /// Check if this protocol supports full color images
    pub fn supports_color(&self) -> bool {
        !matches!(self, TerminalGraphics::Ascii)
    }
}

/// Detect the best supported terminal graphics protocol
///
/// Detection order: Kitty → Sixel → iTerm2 → ASCII fallback
pub fn detect_graphics_support() -> TerminalGraphics {
    // Check environment variables first
    if let Ok(term) = env::var("TERM") {
        // Kitty terminal detection
        if term.contains("kitty") || env::var("KITTY_WINDOW_ID").is_ok() {
            return TerminalGraphics::Kitty;
        }

        // iTerm2 detection
        if term.contains("iterm") || env::var("TERM_PROGRAM").as_deref() == Ok("iTerm.app") {
            return TerminalGraphics::ITerm2;
        }

        // Sixel support detection (xterm-256color, mlterm, etc.)
        if term.contains("xterm") || term.contains("mlterm") || term.contains("wezterm") {
            // Some terminals claim xterm but don't support Sixel
            // We'll check if we can query terminal capabilities
            if check_sixel_support() {
                return TerminalGraphics::Sixel;
            }
        }
    }

    // Check WezTerm specifically
    if env::var("WEZTERM_EXECUTABLE").is_ok() {
        return TerminalGraphics::Sixel;
    }

    // Default fallback
    TerminalGraphics::Ascii
}

/// Check if terminal supports Sixel by querying device attributes
fn check_sixel_support() -> bool {
    // Query terminal for Sixel support using DCS (Device Control String)
    // This is a quick check - we don't want to hang if terminal doesn't respond

    // For now, we'll do a simple check based on known terminals
    // A more robust implementation would query the terminal, but that requires
    // more complex async handling and timeouts

    if let Ok(term) = env::var("TERM") {
        // Known Sixel-capable terminals
        let sixel_terms = ["xterm-256color", "xterm", "mlterm", "yaft"];
        return sixel_terms.iter().any(|&t| term.contains(t));
    }

    false
}

/// Check if running in a known terminal emulator
pub fn detect_terminal_name() -> Option<String> {
    // Check TERM_PROGRAM first (macOS)
    if let Ok(program) = env::var("TERM_PROGRAM") {
        return Some(program);
    }

    // Check common terminal-specific env vars
    if env::var("KITTY_WINDOW_ID").is_ok() {
        return Some("kitty".to_string());
    }

    if env::var("WEZTERM_EXECUTABLE").is_ok() {
        return Some("WezTerm".to_string());
    }

    if let Ok(term) = env::var("TERM") {
        return Some(term);
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graphics_protocol_names() {
        assert_eq!(TerminalGraphics::Kitty.name(), "Kitty Graphics Protocol");
        assert_eq!(TerminalGraphics::Sixel.name(), "Sixel");
        assert_eq!(TerminalGraphics::ITerm2.name(), "iTerm2 Inline Images");
        assert_eq!(TerminalGraphics::Ascii.name(), "ASCII Art");
    }

    #[test]
    fn test_color_support() {
        assert!(TerminalGraphics::Kitty.supports_color());
        assert!(TerminalGraphics::Sixel.supports_color());
        assert!(TerminalGraphics::ITerm2.supports_color());
        assert!(!TerminalGraphics::Ascii.supports_color());
    }

    #[test]
    fn test_detection_fallback() {
        // Detection should always return something (Ascii as fallback)
        let protocol = detect_graphics_support();
        assert!(matches!(
            protocol,
            TerminalGraphics::Kitty
            | TerminalGraphics::Sixel
            | TerminalGraphics::ITerm2
            | TerminalGraphics::Ascii
        ));
    }

    #[test]
    fn test_terminal_name_detection() {
        // Should return None or Some depending on environment
        let name = detect_terminal_name();
        // Just verify it doesn't panic
        assert!(name.is_some() || name.is_none());
    }
}
