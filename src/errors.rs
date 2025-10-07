use std::fmt;

/// Custom error types for the Leaf ebook viewer
#[derive(Debug)]
pub enum BookError {
    /// Format is not supported
    UnsupportedFormat(String),

    /// Error parsing ebook file
    ParseError(String),

    /// Conversion from MOBI/AZW3 to EPUB failed
    ConversionFailed(String),

    /// Calibre CLI tool not found (required for MOBI/AZW3)
    CalibreNotFound,

    /// IO error occurred
    IoError(std::io::Error),

    /// Invalid file path or file not found
    FileNotFound(String),

    /// Chapter or page index out of bounds
    InvalidIndex(usize),

    /// AI-related errors
    AiError(String),

    /// Cache-related errors
    CacheError(String),

    /// No AI provider available
    NoAiProvider,

    /// AI request timeout
    AiTimeout,
}

impl fmt::Display for BookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BookError::UnsupportedFormat(format) => {
                write!(f, "Unsupported ebook format: {}", format)
            }
            BookError::ParseError(msg) => {
                write!(f, "Failed to parse ebook: {}", msg)
            }
            BookError::ConversionFailed(msg) => {
                write!(f, "Conversion failed: {}", msg)
            }
            BookError::CalibreNotFound => {
                write!(
                    f,
                    "Calibre not found. Install it for MOBI/AZW3 support: https://calibre-ebook.com/download"
                )
            }
            BookError::IoError(err) => {
                write!(f, "IO error: {}", err)
            }
            BookError::FileNotFound(path) => {
                write!(f, "File not found: {}", path)
            }
            BookError::InvalidIndex(index) => {
                write!(f, "Invalid chapter/page index: {}", index)
            }
            BookError::AiError(msg) => {
                write!(f, "AI error: {}", msg)
            }
            BookError::CacheError(msg) => {
                write!(f, "Cache error: {}", msg)
            }
            BookError::NoAiProvider => {
                write!(f, "No AI provider available")
            }
            BookError::AiTimeout => {
                write!(f, "AI request timeout")
            }
        }
    }
}

impl std::error::Error for BookError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            BookError::IoError(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for BookError {
    fn from(err: std::io::Error) -> Self {
        BookError::IoError(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = BookError::UnsupportedFormat("TXT".to_string());
        assert_eq!(err.to_string(), "Unsupported ebook format: TXT");
    }

    #[test]
    fn test_calibre_not_found_message() {
        let err = BookError::CalibreNotFound;
        assert!(err.to_string().contains("Calibre"));
        assert!(err.to_string().contains("https://"));
    }

    #[test]
    fn test_io_error_conversion() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "test");
        let book_err: BookError = io_err.into();

        match book_err {
            BookError::IoError(_) => (),
            _ => panic!("Expected IoError variant"),
        }
    }
}
