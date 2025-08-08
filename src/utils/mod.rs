//! # WebPDF Utils Module
//! 
//! Core utilities for the WebPDF browser engine, providing:
//! - Unified error handling system
//! - Configuration framework
//! - Common data structures and helpers
//!
//! This module serves as the foundation for all other modules in the system.

pub mod error;
pub mod config;
pub mod cache;
pub mod diagnostics;

// Re-export commonly used items
pub use error::{WebPdfError, WebPdfResult};
pub use config::{Config, ConfigBuilder};
pub use cache::{LruCache, TtlCache, CacheConfig, CacheStats};
pub use diagnostics::{Metrics, Timer, Profiler, MemoryTracker, DiagnosticsConfig};

/// Common result type used throughout the WebPDF library
pub type Result<T> = std::result::Result<T, WebPdfError>;

/// Version information for the WebPDF engine
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Default buffer size for various operations
pub const DEFAULT_BUFFER_SIZE: usize = 8192;

/// Maximum supported document size in bytes
pub const MAX_DOCUMENT_SIZE: usize = 100 * 1024 * 1024; // 100MB

/// Common constants for CSS values
pub mod css {
    /// Default font size in points
    pub const DEFAULT_FONT_SIZE: f32 = 12.0;
    
    /// Default line height multiplier
    pub const DEFAULT_LINE_HEIGHT: f32 = 1.2;
    
    /// Default margin in points
    pub const DEFAULT_MARGIN: f32 = 72.0; // 1 inch
}

/// Common constants for PDF generation
pub mod pdf {
    /// Default PDF page width in points (8.5 inches)
    pub const DEFAULT_PAGE_WIDTH: f32 = 612.0;
    
    /// Default PDF page height in points (11 inches)
    pub const DEFAULT_PAGE_HEIGHT: f32 = 792.0;
    
    /// Default PDF resolution in DPI
    pub const DEFAULT_DPI: f32 = 72.0;
}

/// Helper macros for error creation and handling
#[macro_export]
macro_rules! webpdf_error {
    ($variant:ident, $($field:ident: $value:expr),* $(,)?) => {
        $crate::utils::error::WebPdfError::$variant {
            $($field: $value.into()),*
        }
    };
}

#[macro_export]
macro_rules! webpdf_bail {
    ($variant:ident, $($field:ident: $value:expr),* $(,)?) => {
        return Err(webpdf_error!($variant, $($field: $value),*));
    };
}

#[macro_export]
macro_rules! webpdf_ensure {
    ($condition:expr, $variant:ident, $($field:ident: $value:expr),* $(,)?) => {
        if !($condition) {
            webpdf_bail!($variant, $($field: $value),*);
        }
    };
}

/// Utility macros for debugging and tracing
#[macro_export]
macro_rules! webpdf_debug {
    ($($arg:tt)*) => {
        #[cfg(debug_assertions)]
        println!("[WebPDF DEBUG] {}", format!($($arg)*));
    };
}

#[macro_export]
macro_rules! webpdf_trace {
    ($($arg:tt)*) => {
        #[cfg(feature = "trace")]
        println!("[WebPDF TRACE] {}", format!($($arg)*));
    };
}

/// Helper function to validate string input
pub fn validate_string_input(input: &str, max_length: usize, name: &str) -> Result<()> {
    if input.is_empty() {
        return Err(WebPdfError::ValidationError {
            field: name.to_string(),
            message: "cannot be empty".to_string(),
        });
    }
    
    if input.len() > max_length {
        return Err(WebPdfError::ValidationError {
            field: name.to_string(),
            message: format!("exceeds maximum length of {} characters", max_length),
        });
    }
    
    Ok(())
}

/// Helper function to clamp numeric values
pub fn clamp<T: PartialOrd>(value: T, min: T, max: T) -> T {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_string_input() {
        assert!(validate_string_input("valid", 10, "test").is_ok());
        assert!(validate_string_input("", 10, "test").is_err());
        assert!(validate_string_input("too_long_string", 5, "test").is_err());
    }

    #[test]
    fn test_clamp() {
        assert_eq!(clamp(5, 0, 10), 5);
        assert_eq!(clamp(-1, 0, 10), 0);
        assert_eq!(clamp(15, 0, 10), 10);
    }
}