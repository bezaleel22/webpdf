//! # Legacy API Compatibility Layer
//!
//! This module provides backward compatibility for legacy WebPDF APIs while internally
//! mapping to the new architecture. All legacy APIs are marked as deprecated with
//! migration guidance.
//!
//! ## Migration Status
//!
//! - **Legacy Core APIs** → `DocumentPipeline` and `DocumentBuilder`
//! - **Legacy Embedded APIs** → Enhanced `DocumentBuilder` with validation
//! - **Legacy Text APIs** → Advanced `FontManager` and text rendering system
//!
//! ## Compatibility Matrix
//!
//! | Legacy Module | New Module | Status | Migration Path |
//! |---------------|------------|--------|----------------|
//! | `core::Document` | `document::DocumentPipeline` | ✅ Compatible | Direct mapping |
//! | `core::Pipeline` | `document::api::DocumentBuilder` | ✅ Compatible | API bridging |
//! | `embedded::EmbeddedDocument` | `document::api::DocumentBuilder` | ✅ Enhanced | Feature parity+ |
//! | `text::FontManager` | `render::text::fonts` | ✅ Enhanced | Improved caching |
//! | `text::Typography` | `render::text::typography` | ✅ Enhanced | Advanced features |
//!
//! ## Usage Example
//!
//! ```rust
//! // Legacy API (deprecated but still works)
//! use webpdf::legacy_compat::core::Document;
//! let doc = Document::new()?;
//! let pdf = doc.process_html("<h1>Hello</h1>")?;
//!
//! // New API (recommended)
//! use webpdf::DocumentBuilder;
//! let pdf = DocumentBuilder::new()
//!     .html("<h1>Hello</h1>")
//!     .build()?;
//! ```

pub mod core;
pub mod embedded;
pub mod text;

// Re-export legacy types for backward compatibility
pub use core::{Document, Pipeline, LegacyConfig};
pub use embedded::{EmbeddedDocument, EmbeddedDocumentBuilder, ValidationLevel};
pub use text::{FontManager as LegacyFontManager, Typography, TextLayout as LegacyTextLayout};

use crate::utils::{WebPdfError, WebPdfResult};

/// Legacy error conversion for backward compatibility
#[deprecated(since = "2.0.0", note = "Use WebPdfError directly")]
pub type LegacyError = WebPdfError;

/// Legacy result type for backward compatibility
#[deprecated(since = "2.0.0", note = "Use WebPdfResult directly")]
pub type LegacyResult<T> = WebPdfResult<T>;

/// Convert new error to legacy format (identity conversion)
#[deprecated(since = "2.0.0", note = "Use WebPdfError directly")]
pub fn convert_error(error: WebPdfError) -> WebPdfError {
    error
}

/// Legacy initialization function
#[deprecated(since = "2.0.0", note = "Use DocumentProcessor::new() instead")]
pub fn init_legacy_engine() -> WebPdfResult<()> {
    // No-op - new engine doesn't require explicit initialization
    Ok(())
}

/// Legacy cleanup function
#[deprecated(since = "2.0.0", note = "No cleanup required in new engine")]
pub fn cleanup_legacy_engine() {
    // No-op - new engine handles cleanup automatically
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_legacy_types_work() {
        // Test that legacy type aliases work
        let _: LegacyResult<()> = Ok(());
        let _error: LegacyError = WebPdfError::ConfigError {
            field: "test".to_string(),
            message: "test".to_string(),
        };
    }

    #[test]
    fn test_legacy_functions() {
        assert!(init_legacy_engine().is_ok());
        cleanup_legacy_engine(); // Should not panic
    }
}