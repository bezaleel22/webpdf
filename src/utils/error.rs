//! # WebPDF Error Handling System
//!
//! Comprehensive error handling for the WebPDF browser engine.
//! Provides categorized errors, recovery mechanisms, and helpful debugging information.

use std::fmt;
use thiserror::Error;

/// Main error type for the WebPDF library
/// 
/// This enum covers all possible error conditions across all modules,
/// providing structured error information for proper handling and recovery.
#[derive(Error, Debug)]
pub enum WebPdfError {
    // === Core Engine Errors ===
    /// General engine initialization or runtime errors
    #[error("Engine error: {message}")]
    EngineError { message: String },

    /// Memory allocation or management errors
    #[error("Memory error: {message}")]
    MemoryError { message: String },

    /// Threading or concurrency errors
    #[error("Concurrency error: {message}")]
    ConcurrencyError { message: String },

    // === DOM Module Errors ===
    /// HTML parsing errors with location information
    #[error("HTML parse error at line {line}, column {column}: {message}")]
    HtmlParseError {
        message: String,
        line: usize,
        column: usize,
    },

    /// DOM tree construction errors
    #[error("DOM construction error: {message}")]
    DomConstructionError { message: String },

    /// DOM traversal or query errors
    #[error("DOM traversal error: {message}")]
    DomTraversalError { message: String },

    /// Invalid DOM node operation
    #[error("Invalid DOM operation: {operation} on {node_type}")]
    InvalidDomOperation {
        operation: String,
        node_type: String,
    },

    // === CSS Module Errors ===
    /// CSS parsing errors with location information
    #[error("CSS parse error at line {line}, column {column}: {message}")]
    CssParseError {
        message: String,
        line: usize,
        column: usize,
        property: Option<String>,
    },

    /// CSS selector parsing errors
    #[error("Invalid CSS selector: {selector}")]
    InvalidCssSelector { selector: String },

    /// CSS value validation errors
    #[error("Invalid CSS value for property '{property}': {value}")]
    InvalidCssValue { property: String, value: String },

    /// Style cascade resolution errors
    #[error("Style cascade error: {message}")]
    StyleCascadeError { message: String },

    /// Unsupported CSS feature
    #[error("Unsupported CSS feature: {feature}")]
    UnsupportedCssFeature { feature: String },

    // === Layout Engine Errors ===
    /// Layout calculation errors
    #[error("Layout calculation error: {message}")]
    LayoutError { message: String },

    /// Box model constraint violations
    #[error("Box model constraint violation: {constraint}")]
    BoxModelError { constraint: String },

    /// Positioning calculation errors
    #[error("Positioning error for element '{element_id}': {message}")]
    PositioningError {
        element_id: String,
        message: String,
    },

    /// Flow layout errors
    #[error("Flow layout error: {message}")]
    FlowLayoutError { message: String },

    /// Flexbox layout errors
    #[error("Flexbox layout error: {message}")]
    FlexboxError { message: String },

    /// Grid layout errors
    #[error("Grid layout error: {message}")]
    GridLayoutError { message: String },

    // === Text Engine Errors ===
    /// Font loading or management errors
    #[error("Font error: {message}")]
    FontError { message: String },

    /// Font not found error
    #[error("Font not found: {font_family}")]
    FontNotFound { font_family: String },

    /// Text shaping errors
    #[error("Text shaping error: {message}")]
    TextShapingError { message: String },

    /// Typography calculation errors
    #[error("Typography error: {message}")]
    TypographyError { message: String },

    /// Text measurement errors
    #[error("Text measurement error: {message}")]
    TextMeasurementError { message: String },

    // === PDF Renderer Errors ===
    /// PDF generation errors
    #[error("PDF generation error: {message}")]
    PdfGenerationError { message: String },

    /// PDF writing/output errors
    #[error("PDF output error: {message}")]
    PdfOutputError { message: String },

    /// PDF compression errors
    #[error("PDF compression error: {message}")]
    PdfCompressionError { message: String },

    /// PDF structure validation errors
    #[error("PDF structure error: {message}")]
    PdfStructureError { message: String },

    /// General rendering errors
    #[error("Render error: {message}")]
    RenderError { message: String },

    // === Resource Management Errors ===
    /// Image loading or processing errors
    #[error("Image error: {message}")]
    ImageError { message: String },

    /// Network request errors
    #[error("Network error: {url} - {message}")]
    NetworkError { url: String, message: String },

    /// File I/O errors
    #[error("File I/O error: {path} - {message}")]
    FileError { path: String, message: String },

    /// Resource not found
    #[error("Resource not found: {resource}")]
    ResourceNotFound { resource: String },

    /// Resource format not supported
    #[error("Unsupported resource format: {format} for {resource}")]
    UnsupportedResourceFormat { format: String, resource: String },

    // === Configuration Errors ===
    /// Configuration validation errors
    #[error("Configuration validation error in field '{field}': {message}")]
    ConfigError { field: String, message: String },

    /// Configuration loading errors
    #[error("Configuration loading error: {message}")]
    ConfigLoadError { message: String },

    /// Invalid configuration value
    #[error("Invalid configuration value for '{key}': {value}")]
    InvalidConfigValue { key: String, value: String },

    // === Validation Errors ===
    /// Input validation errors
    #[error("Validation error in field '{field}': {message}")]
    ValidationError { field: String, message: String },

    /// Constraint violation errors
    #[error("Constraint violation: {constraint}")]
    ConstraintViolation { constraint: String },

    /// Range validation errors
    #[error("Value {value} is out of range [{min}, {max}] for field '{field}'")]
    RangeError {
        field: String,
        value: String,
        min: String,
        max: String,
    },

    // === Security Errors ===
    /// Security policy violations
    #[error("Security policy violation: {policy}")]
    SecurityError { policy: String },

    /// Resource access denied
    #[error("Access denied to resource: {resource}")]
    AccessDenied { resource: String },

    // === Performance Errors ===
    /// Operation timeout
    #[error("Operation timeout: {operation} exceeded {timeout_ms}ms")]
    TimeoutError {
        operation: String,
        timeout_ms: u64,
    },

    /// Memory limit exceeded
    #[error("Memory limit exceeded: {current} > {limit}")]
    MemoryLimitExceeded { current: String, limit: String },

    /// Processing limit exceeded
    #[error("Processing limit exceeded for {resource}")]
    ProcessingLimitExceeded { resource: String },

    // === External Library Errors ===
    /// Third-party library errors
    #[error("External library error ({library}): {message}")]
    ExternalLibraryError { library: String, message: String },

    // === Catch-all for unexpected errors ===
    /// Unexpected internal errors
    #[error("Internal error: {message}")]
    InternalError { message: String },
}

/// Convenient result type for WebPDF operations
pub type WebPdfResult<T> = Result<T, WebPdfError>;

/// Error context for providing additional debugging information
#[derive(Debug, Clone)]
pub struct ErrorContext {
    /// Operation being performed when error occurred
    pub operation: String,
    /// File or resource being processed
    pub resource: Option<String>,
    /// Line number in source (for parsing errors)
    pub line: Option<usize>,
    /// Column number in source (for parsing errors)
    pub column: Option<usize>,
    /// Additional context data
    pub metadata: std::collections::HashMap<String, String>,
}

impl ErrorContext {
    /// Create a new error context
    pub fn new(operation: impl Into<String>) -> Self {
        Self {
            operation: operation.into(),
            resource: None,
            line: None,
            column: None,
            metadata: std::collections::HashMap::new(),
        }
    }

    /// Add resource information to the context
    pub fn with_resource(mut self, resource: impl Into<String>) -> Self {
        self.resource = Some(resource.into());
        self
    }

    /// Add location information to the context
    pub fn with_location(mut self, line: usize, column: usize) -> Self {
        self.line = Some(line);
        self.column = Some(column);
        self
    }

    /// Add metadata to the context
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }
}

/// Error recovery strategy enumeration
#[derive(Debug, Clone, PartialEq)]
pub enum RecoveryStrategy {
    /// Abort the operation immediately
    Abort,
    /// Skip the problematic item and continue
    Skip,
    /// Use a fallback value or method
    Fallback,
    /// Retry the operation with modified parameters
    Retry,
    /// Continue with degraded functionality
    Degraded,
}

impl WebPdfError {
    /// Determine if this error is recoverable and suggest a recovery strategy
    pub fn recovery_strategy(&self) -> RecoveryStrategy {
        match self {
            // Parsing errors can often be recovered from by skipping invalid content
            WebPdfError::HtmlParseError { .. } | WebPdfError::CssParseError { .. } => {
                RecoveryStrategy::Skip
            }

            // Network errors can be retried
            WebPdfError::NetworkError { .. } | WebPdfError::TimeoutError { .. } => {
                RecoveryStrategy::Retry
            }

            // Resource not found can fall back to defaults
            WebPdfError::ResourceNotFound { .. } | WebPdfError::FontNotFound { .. } => {
                RecoveryStrategy::Fallback
            }

            // Unsupported features can be skipped with degraded functionality
            WebPdfError::UnsupportedCssFeature { .. }
            | WebPdfError::UnsupportedResourceFormat { .. } => RecoveryStrategy::Degraded,

            // Validation errors typically require user intervention
            WebPdfError::ValidationError { .. }
            | WebPdfError::ConfigError { .. }
            | WebPdfError::ConstraintViolation { .. }
            | WebPdfError::RangeError { .. } => RecoveryStrategy::Abort,

            // Security errors must always abort
            WebPdfError::SecurityError { .. } | WebPdfError::AccessDenied { .. } => {
                RecoveryStrategy::Abort
            }

            // Memory and system errors usually require abortion
            WebPdfError::MemoryError { .. }
            | WebPdfError::MemoryLimitExceeded { .. }
            | WebPdfError::InternalError { .. } => RecoveryStrategy::Abort,

            // Other errors can often be skipped or fallen back from
            _ => RecoveryStrategy::Fallback,
        }
    }

    /// Check if this error is retryable
    pub fn is_retryable(&self) -> bool {
        matches!(self.recovery_strategy(), RecoveryStrategy::Retry)
    }

    /// Check if this error is fatal (cannot be recovered from)
    pub fn is_fatal(&self) -> bool {
        matches!(
            self,
            WebPdfError::MemoryError { .. }
                | WebPdfError::InternalError { .. }
                | WebPdfError::SecurityError { .. }
                | WebPdfError::AccessDenied { .. }
        )
    }

    /// Get error category for logging and metrics
    pub fn category(&self) -> &'static str {
        match self {
            WebPdfError::EngineError { .. }
            | WebPdfError::MemoryError { .. }
            | WebPdfError::ConcurrencyError { .. } => "core",

            WebPdfError::HtmlParseError { .. }
            | WebPdfError::DomConstructionError { .. }
            | WebPdfError::DomTraversalError { .. }
            | WebPdfError::InvalidDomOperation { .. } => "dom",

            WebPdfError::CssParseError { .. }
            | WebPdfError::InvalidCssSelector { .. }
            | WebPdfError::InvalidCssValue { .. }
            | WebPdfError::StyleCascadeError { .. }
            | WebPdfError::UnsupportedCssFeature { .. } => "css",

            WebPdfError::LayoutError { .. }
            | WebPdfError::BoxModelError { .. }
            | WebPdfError::PositioningError { .. }
            | WebPdfError::FlowLayoutError { .. }
            | WebPdfError::FlexboxError { .. }
            | WebPdfError::GridLayoutError { .. } => "layout",

            WebPdfError::FontError { .. }
            | WebPdfError::FontNotFound { .. }
            | WebPdfError::TextShapingError { .. }
            | WebPdfError::TypographyError { .. }
            | WebPdfError::TextMeasurementError { .. } => "text",

            WebPdfError::PdfGenerationError { .. }
            | WebPdfError::PdfOutputError { .. }
            | WebPdfError::PdfCompressionError { .. }
            | WebPdfError::PdfStructureError { .. }
            | WebPdfError::RenderError { .. } => "pdf",

            WebPdfError::ImageError { .. }
            | WebPdfError::NetworkError { .. }
            | WebPdfError::FileError { .. }
            | WebPdfError::ResourceNotFound { .. }
            | WebPdfError::UnsupportedResourceFormat { .. } => "resource",

            WebPdfError::ConfigError { .. }
            | WebPdfError::ConfigLoadError { .. }
            | WebPdfError::InvalidConfigValue { .. } => "config",

            WebPdfError::ValidationError { .. }
            | WebPdfError::ConstraintViolation { .. }
            | WebPdfError::RangeError { .. } => "validation",

            WebPdfError::SecurityError { .. } | WebPdfError::AccessDenied { .. } => "security",

            WebPdfError::TimeoutError { .. }
            | WebPdfError::MemoryLimitExceeded { .. }
            | WebPdfError::ProcessingLimitExceeded { .. } => "performance",

            WebPdfError::ExternalLibraryError { .. } => "external",

            WebPdfError::InternalError { .. } => "internal",
        }
    }
}

// Conversion traits for common error types
impl From<std::io::Error> for WebPdfError {
    fn from(error: std::io::Error) -> Self {
        WebPdfError::FileError {
            path: "unknown".to_string(),
            message: error.to_string(),
        }
    }
}

impl From<std::fmt::Error> for WebPdfError {
    fn from(error: std::fmt::Error) -> Self {
        WebPdfError::InternalError {
            message: format!("Format error: {}", error),
        }
    }
}

impl From<serde_json::Error> for WebPdfError {
    fn from(error: serde_json::Error) -> Self {
        WebPdfError::ConfigLoadError {
            message: format!("JSON parsing error: {}", error),
        }
    }
}

impl From<taffy::TaffyError> for WebPdfError {
    fn from(error: taffy::TaffyError) -> Self {
        WebPdfError::LayoutError {
            message: format!("Taffy layout error: {:?}", error),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[test]
    fn test_error_categories() {
        let error = WebPdfError::HtmlParseError {
            message: "test".to_string(),
            line: 1,
            column: 1,
        };
        assert_eq!(error.category(), "dom");

        let error = WebPdfError::CssParseError {
            message: "test".to_string(),
            line: 1,
            column: 1,
            property: None,
        };
        assert_eq!(error.category(), "css");
    }

    #[test]
    fn test_recovery_strategies() {
        let parse_error = WebPdfError::CssParseError {
            message: "test".to_string(),
            line: 1,
            column: 1,
            property: None,
        };
        assert_eq!(parse_error.recovery_strategy(), RecoveryStrategy::Skip);

        let security_error = WebPdfError::SecurityError {
            policy: "test".to_string(),
        };
        assert_eq!(security_error.recovery_strategy(), RecoveryStrategy::Abort);
        assert!(security_error.is_fatal());
    }

    #[test]
    fn test_error_context() {
        let context = ErrorContext::new("parsing")
            .with_resource("test.html")
            .with_location(10, 5)
            .with_metadata("element", "div");

        assert_eq!(context.operation, "parsing");
        assert_eq!(context.resource, Some("test.html".to_string()));
        assert_eq!(context.line, Some(10));
        assert_eq!(context.column, Some(5));
        assert_eq!(context.metadata.get("element"), Some(&"div".to_string()));
    }

    #[test]
    fn test_error_conversions() {
        let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "File not found");
        let webpdf_error = WebPdfError::from(io_error);
        
        match webpdf_error {
            WebPdfError::FileError { path, message } => {
                assert_eq!(path, "unknown");
                assert!(message.contains("File not found"));
            }
            _ => panic!("Wrong error type"),
        }
    }

    #[test]
    fn test_error_properties() {
        let retry_error = WebPdfError::NetworkError {
            url: "http://example.com".to_string(),
            message: "Connection failed".to_string(),
        };
        assert!(retry_error.is_retryable());
        assert!(!retry_error.is_fatal());

        let fatal_error = WebPdfError::MemoryError {
            message: "Out of memory".to_string(),
        };
        assert!(!fatal_error.is_retryable());
        assert!(fatal_error.is_fatal());
    }
}