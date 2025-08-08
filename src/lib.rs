//! WebPDF - A high-performance HTML-to-PDF conversion library
//!
//! WebPDF provides a comprehensive solution for converting HTML documents to PDF,
//! with support for modern CSS features, responsive layouts, and high-quality rendering.
//!
//! # Features
//!
//! - **Modern HTML5 and CSS3 support** - Full support for HTML5 parsing and CSS3 styling
//! - **Advanced layout engines** - CSS Grid, Flexbox, and Block layout algorithms
//! - **High-quality text rendering** - Advanced typography with proper font handling
//! - **Flexible configuration** - Comprehensive options for page settings, fonts, and rendering
//! - **Production-ready** - Robust error handling, memory safety, and performance optimization
//!
//! # Quick Start
//!
//! ```rust,no_run
//! use webpdf::{Config, WebPdfResult};
//!
//! fn main() -> WebPdfResult<()> {
//!     let config = Config::builder()
//!         .viewport(1024.0, 768.0)
//!         .dpi(150.0)
//!         .default_font("Arial")
//!         .build()?;
//!     
//!     // HTML to PDF conversion would go here
//!     Ok(())
//! }
//! ```
//!
//! # Architecture
//!
//! WebPDF follows a modular browser engine architecture:
//!
//! - **Utils Module** - Unified error handling and configuration framework
//! - **Parser Module** - HTML/CSS parsing with proper error recovery
//! - **Style Module** - CSS cascade and computed style resolution
//! - **Layout Module** - Taffy-based layout engine with text measurement
//! - **Render Module** - PDF generation with Krilla backend
//! - **Text Module** - Advanced typography with Parley integration
//!
//! # Error Handling
//!
//! WebPDF uses a comprehensive error system that categorizes errors by module
//! and provides recovery strategies:
//!
//! ```rust,no_run
//! use webpdf::{WebPdfError, WebPdfResult};
//!
//! fn handle_error(result: WebPdfResult<()>) {
//!     match result {
//!         Ok(()) => println!("Success!"),
//!         Err(error) => {
//!             println!("Error category: {}", error.category());
//!             println!("Is retryable: {}", error.is_retryable());
//!             println!("Recovery strategy: {:?}", error.recovery_strategy());
//!         }
//!     }
//! }
//! ```

// === Public API Modules ===

/// Core utilities module providing error handling and configuration
pub mod utils;

/// Parser module - Phase 2 Implementation
///
/// Production-ready HTML/CSS parsing with DOM tree construction,
/// CSS rule processing, and comprehensive error handling.
pub mod parser;

/// Style module - Phase 3 Implementation
///
/// CSS cascade engine, computed style generation, and styled DOM tree construction
/// with performance optimizations and comprehensive style computation.
pub mod style;

/// Layout module - Phase 4 Implementation
///
/// CSS layout engine with Taffy integration, text measurement with Parley,
/// and comprehensive box model implementation with performance optimization.
pub mod layout;
/// Render module - Phase 5 Implementation
///
/// PDF rendering engine with Krilla backend, comprehensive text rendering with Parley,
/// graphics rendering, and modular font management system.
pub mod render;

/// Document module - Phase 6 Implementation
///
/// High-level document processing pipeline that orchestrates parser → style → layout → render
/// workflow with context management, resource handling, and user-friendly APIs.
pub mod document;

/// Legacy compatibility module
///
/// Provides backward compatibility for legacy APIs while internally mapping to the new architecture.
/// All legacy APIs are marked as deprecated with migration guidance.
///
/// # Migration Status
///
/// - **Legacy Core APIs** → `DocumentPipeline` and `DocumentBuilder`
/// - **Legacy Embedded APIs** → Enhanced `DocumentBuilder` with validation
/// - **Legacy Text APIs** → Advanced `FontManager` and text rendering system
///
/// # Usage Example
///
/// ```rust,no_run
/// // Legacy API (deprecated but still works)
/// use webpdf::legacy_compat::core::Document;
/// let mut doc = Document::new().unwrap();
/// let pdf = doc.process_html("<h1>Hello</h1>").unwrap();
///
/// // New API (recommended)
/// use webpdf::DocumentBuilder;
/// let pdf = DocumentBuilder::new()
///     .html("<h1>Hello</h1>")
///     .build().unwrap();
/// ```
pub mod legacy_compat;

/// Prototype module for development and testing
///
/// This module contains the original prototype implementation that serves as a reference
/// and provides backward compatibility for existing examples.
///
/// **Note**: This module is primarily for development and examples. For production use,
/// prefer the main API modules (document, parser, style, layout, render).
pub mod prototype;

// Re-export key types for convenience
pub use utils::{
    config::{
        Config, ConfigBuilder, DebugConfig, LayoutConfig, ParserConfig, RenderConfig, StyleConfig,
        TextConfig,
    },
    error::{ErrorContext, RecoveryStrategy, WebPdfError, WebPdfResult},
    cache::{LruCache, TtlCache, CacheConfig, CacheStats},
    diagnostics::{Metrics, Timer, Profiler, MemoryTracker, DiagnosticsConfig},
    Result,
};

// Re-export parser types
pub use parser::{
    CssParser, CssRule, Declaration, DocumentFragment, DocumentMetadata, HtmlParser,
    ParsedDocument, ParsingStats, Stylesheet, StyleOrigin,
};

// Re-export style types
pub use style::{
    StyleEngine, ComputedStyleSet, StyleTree, StyledNode, CascadeEngine,
    ComputedStyleSystem, StyleTreeBuilder, ElementId
};
// Re-export layout types
pub use layout::{
    LayoutEngine, LayoutTree, LayoutResult, LayoutMetrics, LayoutContext,
    Viewport, TextMeasurer, BoxModel, BoxModelCalculator, LayoutComputation,
    LayoutHint, InvalidationReason
};

// Re-export render types
pub use render::{
    RenderEngine, RenderBackend, KrillaBackend, BackendCapabilities,
    PdfDocument, PdfPage, PageSize, FontSet, DocumentSettings,
    graphics::GraphicsRenderer,
    text::{TextRenderer, FontManager, GlyphRenderer, TextLayout}
};

// Re-export document types
pub use document::{
    Document, DocumentProcessor, DocumentBuilder, DocumentPipeline, DocumentContext,
    DocumentConfiguration, DocumentState, DocumentMetrics, ProcessingStage,
    BatchDocument, BatchResult, BatchMetrics, html_to_pdf, html_css_to_pdf
};
// Re-export common constants
pub use utils::{
    css::{DEFAULT_FONT_SIZE, DEFAULT_LINE_HEIGHT, DEFAULT_MARGIN},
    pdf::{DEFAULT_DPI, DEFAULT_PAGE_HEIGHT, DEFAULT_PAGE_WIDTH},
    DEFAULT_BUFFER_SIZE, MAX_DOCUMENT_SIZE, VERSION,
};

// Re-export utility functions
pub use utils::{clamp, validate_string_input};

// Utility macros are already exported via #[macro_export] in utils module

/// Version information
pub const WEBPDF_VERSION: &str = VERSION;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_consistency() {
        assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
        assert_eq!(WEBPDF_VERSION, VERSION);
    }

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_builder() {
        let result = Config::builder()
            .viewport(800.0, 600.0)
            .dpi(96.0)
            .default_font("serif")
            .font_size(12.0)
            .build();

        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.layout.viewport_width, 800.0);
        assert_eq!(config.render.dpi, 96.0);
    }

    #[test]
    fn test_error_system() {
        let error = WebPdfError::ConfigError {
            field: "test".to_string(),
            message: "test error".to_string(),
        };

        assert_eq!(error.category(), "config");
        assert!(!error.is_retryable());
        assert_eq!(error.recovery_strategy(), RecoveryStrategy::Abort);
    }

    #[test]
    fn test_utility_functions() {
        assert!(validate_string_input("valid", 10, "test").is_ok());
        assert!(validate_string_input("", 10, "test").is_err());

        assert_eq!(clamp(5, 0, 10), 5);
        assert_eq!(clamp(-1, 0, 10), 0);
        assert_eq!(clamp(15, 0, 10), 10);
    }

    #[test]
    fn test_error_macros() {
        let error = webpdf_error!(ValidationError,
            field: "test_field",
            message: "test_message"
        );

        assert_eq!(error.category(), "validation");

        // Test the format
        let error_str = format!("{}", error);
        assert!(error_str.contains("test_field"));
        assert!(error_str.contains("test_message"));
    }

    #[test]
    fn test_constants() {
        assert!(DEFAULT_FONT_SIZE > 0.0);
        assert!(DEFAULT_LINE_HEIGHT > 0.0);
        assert!(DEFAULT_MARGIN > 0.0);
        assert!(DEFAULT_PAGE_WIDTH > 0.0);
        assert!(DEFAULT_PAGE_HEIGHT > 0.0);
        assert!(DEFAULT_DPI > 0.0);
        assert!(DEFAULT_BUFFER_SIZE > 0);
        assert!(MAX_DOCUMENT_SIZE > 0);
    }
}
