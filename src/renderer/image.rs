// Image rendering (Sixel/Kitty/ASCII) implementation
use super::detection::TerminalGraphics;
use crate::errors::BookError;
use image::DynamicImage;
use viuer::Config;

/// Image renderer supporting multiple terminal protocols
pub struct ImageRenderer {
    protocol: TerminalGraphics,
    width: u32,
}

impl ImageRenderer {
    /// Create a new image renderer for the detected protocol
    pub fn new(protocol: TerminalGraphics) -> Self {
        Self {
            protocol,
            width: 80, // Default to 80 columns
        }
    }

    /// Create renderer with custom width
    pub fn with_width(protocol: TerminalGraphics, width: u32) -> Self {
        Self { protocol, width }
    }

    /// Render image data to the terminal
    pub fn render(&self, image_data: &[u8]) -> crate::Result<()> {
        // Decode the image
        let img = self.decode_image(image_data)?;

        // Create config based on protocol and settings
        let config = self.create_config(self.width);

        // Use viuer to display
        viuer::print(&img, &config)
            .map_err(|e| BookError::ParseError(format!("Failed to render image: {}", e)))?;

        Ok(())
    }

    /// Render image with custom width
    pub fn render_with_width(&self, image_data: &[u8], width: u32) -> crate::Result<()> {
        let img = self.decode_image(image_data)?;
        let config = self.create_config(width);

        viuer::print(&img, &config)
            .map_err(|e| BookError::ParseError(format!("Failed to render image: {}", e)))?;

        Ok(())
    }

    /// Create viuer config based on terminal protocol
    fn create_config(&self, width: u32) -> Config {
        let mut config = Config {
            transparent: true,
            absolute_offset: false,
            width: Some(width),
            ..Default::default()
        };

        // viuer v0.7 uses boolean flags for protocols
        // It auto-detects capabilities, so we just need to enable the right mode
        match self.protocol {
            TerminalGraphics::Kitty => {
                config.use_kitty = true;
            }
            TerminalGraphics::Sixel | TerminalGraphics::ITerm2 => {
                // viuer will auto-detect Sixel/iTerm2 support
                // Just ensure kitty is disabled
                config.use_kitty = false;
            }
            TerminalGraphics::Ascii => {
                // viuer falls back to ASCII blocks when graphics aren't available
                config.use_kitty = false;
            }
        }

        config
    }

    /// Decode image from bytes (auto-detects format)
    fn decode_image(&self, data: &[u8]) -> crate::Result<DynamicImage> {
        // Use image crate's built-in format detection
        let img = image::load_from_memory(data)
            .map_err(|e| BookError::ParseError(format!("Failed to decode image: {}", e)))?;

        Ok(img)
    }

    /// Get the current rendering protocol
    pub fn protocol(&self) -> TerminalGraphics {
        self.protocol
    }

    /// Check if images can be rendered in full color
    pub fn supports_color(&self) -> bool {
        self.protocol.supports_color()
    }

    /// Render image to ASCII art (fallback)
    pub fn render_ascii(&self, image_data: &[u8]) -> crate::Result<String> {
        let img = self.decode_image(image_data)?;

        // Use viuer's ASCII mode
        let mut config = Config::default();
        config.width = Some(80);

        // viuer will automatically use ASCII when other protocols aren't available
        // For now, return a placeholder
        Ok(format!(
            "[Image: {}x{} pixels - ASCII rendering]",
            img.width(),
            img.height()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_renderer_creation() {
        let renderer = ImageRenderer::new(TerminalGraphics::Ascii);
        assert_eq!(renderer.protocol(), TerminalGraphics::Ascii);
        assert!(!renderer.supports_color());

        let renderer = ImageRenderer::new(TerminalGraphics::Kitty);
        assert_eq!(renderer.protocol(), TerminalGraphics::Kitty);
        assert!(renderer.supports_color());
    }

    #[test]
    fn test_decode_invalid_image() {
        let renderer = ImageRenderer::new(TerminalGraphics::Ascii);
        let invalid_data = vec![0u8; 10];
        let result = renderer.decode_image(&invalid_data);
        assert!(result.is_err());
    }
}

