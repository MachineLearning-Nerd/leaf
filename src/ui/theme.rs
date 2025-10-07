// Theme and styling constants for the Leaf reader
use ratatui::style::{Color, Modifier, Style};

/// Color palette for the reader interface
pub struct Theme {
    // Text colors
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_dim: Color,

    // Accent colors
    pub accent_primary: Color,
    pub accent_secondary: Color,
    pub accent_success: Color,

    // UI element colors
    pub border: Color,
    pub background: Color,
    pub highlight: Color,

    // Content styling colors
    pub heading_h1: Color,
    pub heading_h2: Color,
    pub heading_h3: Color,
    pub emphasis: Color,
    pub strong: Color,
    pub link: Color,
    pub quote: Color,
    pub list_marker: Color,
}

impl Theme {
    /// Create the default Leaf theme (warm, readable colors)
    pub fn default() -> Self {
        Self {
            // Warm, readable text colors
            text_primary: Color::Rgb(230, 230, 230),     // Soft white
            text_secondary: Color::Rgb(180, 180, 180),   // Light gray
            text_dim: Color::Rgb(120, 120, 120),         // Dim gray

            // Warm accent colors
            accent_primary: Color::Rgb(139, 195, 139),   // Soft green (leaf theme)
            accent_secondary: Color::Rgb(135, 175, 215), // Soft blue
            accent_success: Color::Rgb(152, 195, 121),   // Success green

            // UI elements
            border: Color::Rgb(80, 80, 80),              // Subtle border
            background: Color::Black,
            highlight: Color::Rgb(60, 80, 60),           // Subtle highlight

            // Content-specific colors
            heading_h1: Color::Rgb(255, 220, 140),       // Warm yellow
            heading_h2: Color::Rgb(230, 200, 130),       // Lighter yellow
            heading_h3: Color::Rgb(200, 180, 120),       // Subtle yellow
            emphasis: Color::Rgb(220, 180, 140),         // Warm orange tint
            strong: Color::Rgb(255, 200, 150),           // Bold orange
            link: Color::Rgb(135, 175, 215),             // Blue
            quote: Color::Rgb(150, 170, 150),            // Soft green
            list_marker: Color::Rgb(139, 195, 139),      // Green bullet
        }
    }
}

/// Pre-defined text styles for common elements
pub struct Styles {
    pub normal: Style,
    pub bold: Style,
    pub italic: Style,
    pub dim: Style,
    pub h1: Style,
    pub h2: Style,
    pub h3: Style,
    pub h4: Style,
    pub emphasis: Style,
    pub strong: Style,
    pub link: Style,
    pub quote: Style,
    pub list_marker: Style,
    pub header: Style,
    pub footer_text: Style,
    pub footer_help: Style,
    pub progress_complete: Style,
    pub progress_incomplete: Style,
    pub cursor: Style,
}

impl Styles {
    pub fn from_theme(theme: &Theme) -> Self {
        Self {
            normal: Style::default().fg(theme.text_primary),

            bold: Style::default()
                .fg(theme.strong)
                .add_modifier(Modifier::BOLD),

            italic: Style::default()
                .fg(theme.emphasis)
                .add_modifier(Modifier::ITALIC),

            dim: Style::default()
                .fg(theme.text_dim)
                .add_modifier(Modifier::DIM),

            h1: Style::default()
                .fg(theme.heading_h1)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),

            h2: Style::default()
                .fg(theme.heading_h2)
                .add_modifier(Modifier::BOLD),

            h3: Style::default()
                .fg(theme.heading_h3)
                .add_modifier(Modifier::BOLD),

            h4: Style::default()
                .fg(theme.heading_h3),

            emphasis: Style::default()
                .fg(theme.emphasis)
                .add_modifier(Modifier::ITALIC),

            strong: Style::default()
                .fg(theme.strong)
                .add_modifier(Modifier::BOLD),

            link: Style::default()
                .fg(theme.link)
                .add_modifier(Modifier::UNDERLINED),

            quote: Style::default()
                .fg(theme.quote)
                .add_modifier(Modifier::ITALIC),

            list_marker: Style::default()
                .fg(theme.list_marker)
                .add_modifier(Modifier::BOLD),

            header: Style::default()
                .fg(theme.accent_primary)
                .add_modifier(Modifier::BOLD),

            footer_text: Style::default()
                .fg(theme.accent_secondary)
                .add_modifier(Modifier::BOLD),

            footer_help: Style::default()
                .fg(theme.text_dim),

            progress_complete: Style::default()
                .fg(theme.accent_success)
                .add_modifier(Modifier::BOLD),

            progress_incomplete: Style::default()
                .fg(theme.text_dim),

            cursor: Style::default()
                .fg(theme.accent_primary)
                .add_modifier(Modifier::SLOW_BLINK),
        }
    }

    /// Get the theme colors for direct access
    pub fn theme_colors(&self) -> &Theme {
        // This is a workaround - we'll store a reference to the theme
        // For now, return the default theme
        static DEFAULT_THEME: once_cell::sync::Lazy<Theme> = once_cell::sync::Lazy::new(Theme::default);
        &DEFAULT_THEME
    }
}

/// Visual markers and decorations
pub struct Markers {
    pub bullet: &'static str,
    pub quote_left: &'static str,
    pub progress_filled: &'static str,
    pub progress_empty: &'static str,
    pub chapter_divider: &'static str,
}

impl Markers {
    pub fn default() -> Self {
        Self {
            bullet: "•",
            quote_left: "┃",
            progress_filled: "━",
            progress_empty: "─",
            chapter_divider: "─",
        }
    }
}
