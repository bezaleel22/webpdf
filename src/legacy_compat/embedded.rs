//! # Legacy Embedded Module Compatibility
//!
//! This module provides backward compatibility for legacy embedded document APIs 
//! while internally mapping to the enhanced DocumentBuilder architecture.
//!
//! ## Migration Guide
//!
//! ### Legacy API → New API
//!
//! ```rust
//! // OLD (deprecated)
//! use webpdf::legacy_compat::embedded::{EmbeddedDocument, EmbeddedDocumentBuilder};
//! let doc = EmbeddedDocumentBuilder::new()
//!     .html("<h1>Hello</h1>")
//!     .css("h1 { color: blue; }")
//!     .validate(true)
//!     .build()?;
//! let pdf = doc.render()?;
//!
//! // NEW (recommended)
//! use webpdf::DocumentBuilder;
//! let pdf = DocumentBuilder::new()
//!     .html("<h1>Hello</h1>")
//!     .css("h1 { color: blue; }")
//!     .build()?;
//! ```

use crate::document::api::{DocumentBuilder, DocumentProcessor, DocumentConfig, Margins};
use crate::layout::Viewport;
use crate::utils::{WebPdfError, WebPdfResult, Config, validate_string_input, clamp};
use std::collections::HashMap;
use std::path::PathBuf;

/// Legacy embedded document for backward compatibility
///
/// **DEPRECATED:** Use [`DocumentBuilder`] instead.
/// 
/// This provides a compatibility layer for legacy EmbeddedDocument APIs.
#[deprecated(since = "2.0.0", note = "Use DocumentBuilder instead")]
pub struct EmbeddedDocument {
    /// HTML content
    html_content: String,
    /// CSS content
    css_content: Option<String>,
    /// Document configuration
    config: EmbeddedConfig,
    /// Validation settings
    validation: ValidationSettings,
}

impl EmbeddedDocument {
    /// Create embedded document from HTML and CSS
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::new().html().css().build()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::new().html().css().build() instead")]
    pub fn from_html_css(html: &str, css: Option<&str>) -> WebPdfResult<Self> {
        validate_string_input(html, 1_000_000, "html_content")?;
        
        if let Some(css_content) = css {
            validate_string_input(css_content, 100_000, "css_content")?;
        }

        Ok(Self {
            html_content: html.to_string(),
            css_content: css.map(|s| s.to_string()),
            config: EmbeddedConfig::default(),
            validation: ValidationSettings::default(),
        })
    }

    /// Render document to PDF
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::build()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::build() instead")]
    pub fn render(&self) -> WebPdfResult<Vec<u8>> {
        let mut builder = DocumentBuilder::new()
            .html(&self.html_content);

        if let Some(css) = &self.css_content {
            builder = builder.css(css);
        }

        // Apply legacy configuration
        builder = builder.viewport(self.config.viewport);
        builder = builder.font_family(&self.config.font_family);
        builder = builder.font_size(self.config.font_size);
        builder = builder.margin(self.config.margins.top);

        builder.build()
    }

    /// Validate document content
    ///
    /// **DEPRECATED:** Validation is now built into the new architecture.
    #[deprecated(since = "2.0.0", note = "Validation is built into the new architecture")]
    pub fn validate(&self) -> WebPdfResult<ValidationResult> {
        // Perform basic validation checks
        let mut issues = Vec::new();

        // Check HTML content
        if self.html_content.trim().is_empty() {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Error,
                message: "HTML content is empty".to_string(),
                location: None,
                suggestion: Some("Provide valid HTML content".to_string()),
            });
        }

        // Check for basic HTML structure
        if !self.html_content.contains('<') || !self.html_content.contains('>') {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Warning,
                message: "HTML content may not contain valid markup".to_string(),
                location: None,
                suggestion: Some("Ensure HTML contains valid tags".to_string()),
            });
        }

        // Check CSS if present
        if let Some(css) = &self.css_content {
            if css.trim().is_empty() {
                issues.push(ValidationIssue {
                    severity: IssueSeverity::Warning,
                    message: "CSS content is empty".to_string(),
                    location: None,
                    suggestion: Some("Remove empty CSS or provide valid styles".to_string()),
                });
            }
        }

        Ok(ValidationResult {
            is_valid: issues.iter().all(|i| i.severity != IssueSeverity::Error),
            issues,
        })
    }

    /// Get document metadata
    ///
    /// **DEPRECATED:** Use document processing metrics instead.
    #[deprecated(since = "2.0.0", note = "Use document processing metrics instead")]
    pub fn metadata(&self) -> DocumentMetadata {
        DocumentMetadata {
            html_size: self.html_content.len(),
            css_size: self.css_content.as_ref().map(|c| c.len()).unwrap_or(0),
            estimated_pages: 1, // Simplified estimation
            has_css: self.css_content.is_some(),
            font_family: self.config.font_family.clone(),
            viewport: self.config.viewport,
        }
    }

    /// Set viewport dimensions
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::viewport()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::viewport() instead")]
    pub fn set_viewport(&mut self, width: f32, height: f32) {
        self.config.viewport = Viewport::new(
            clamp(width, 100.0, 4000.0),
            clamp(height, 100.0, 4000.0),
        );
    }

    /// Set font configuration
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::font_family()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::font_family() instead")]
    pub fn set_font(&mut self, family: &str, size: f32) {
        self.config.font_family = family.to_string();
        self.config.font_size = clamp(size, 6.0, 72.0);
    }

    /// Enable or disable validation
    ///
    /// **DEPRECATED:** Validation is always enabled in the new architecture.
    #[deprecated(since = "2.0.0", note = "Validation is always enabled in the new architecture")]
    pub fn set_validation(&mut self, level: ValidationLevel) {
        self.validation.level = level;
    }
}

/// Legacy embedded document builder for backward compatibility
///
/// **DEPRECATED:** Use [`DocumentBuilder`] instead.
#[deprecated(since = "2.0.0", note = "Use DocumentBuilder instead")]
pub struct EmbeddedDocumentBuilder {
    /// HTML content
    html_content: Option<String>,
    /// CSS content
    css_content: Option<String>,
    /// Configuration
    config: EmbeddedConfig,
    /// Validation settings
    validation: ValidationSettings,
}

impl EmbeddedDocumentBuilder {
    /// Create a new embedded document builder
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::new()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::new() instead")]
    pub fn new() -> Self {
        Self {
            html_content: None,
            css_content: None,
            config: EmbeddedConfig::default(),
            validation: ValidationSettings::default(),
        }
    }

    /// Set HTML content
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::html()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::html() instead")]
    pub fn html(mut self, html: &str) -> Self {
        self.html_content = Some(html.to_string());
        self
    }

    /// Set CSS content
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::css()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::css() instead")]
    pub fn css(mut self, css: &str) -> Self {
        self.css_content = Some(css.to_string());
        self
    }

    /// Set viewport dimensions
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::viewport()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::viewport() instead")]
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.config.viewport = Viewport::new(
            clamp(width, 100.0, 4000.0),
            clamp(height, 100.0, 4000.0),
        );
        self
    }

    /// Set font family
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::font_family()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::font_family() instead")]
    pub fn font_family(mut self, family: &str) -> Self {
        self.config.font_family = family.to_string();
        self
    }

    /// Set font size
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::font_size()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::font_size() instead")]
    pub fn font_size(mut self, size: f32) -> Self {
        self.config.font_size = clamp(size, 6.0, 72.0);
        self
    }

    /// Set page margins
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::margin()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::margin() instead")]
    pub fn margins(mut self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.config.margins = Margins {
            top: clamp(top, 0.0, 144.0),
            right: clamp(right, 0.0, 144.0),
            bottom: clamp(bottom, 0.0, 144.0),
            left: clamp(left, 0.0, 144.0),
        };
        self
    }

    /// Enable validation
    ///
    /// **DEPRECATED:** Validation is always enabled in the new architecture.
    #[deprecated(since = "2.0.0", note = "Validation is always enabled in the new architecture")]
    pub fn validate(mut self, enable: bool) -> Self {
        self.validation.level = if enable {
            ValidationLevel::Strict
        } else {
            ValidationLevel::None
        };
        self
    }

    /// Set validation level
    ///
    /// **DEPRECATED:** Validation is always enabled in the new architecture.
    #[deprecated(since = "2.0.0", note = "Validation is always enabled in the new architecture")]
    pub fn validation_level(mut self, level: ValidationLevel) -> Self {
        self.validation.level = level;
        self
    }

    /// Build the embedded document
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::build()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::build() instead")]
    pub fn build(self) -> WebPdfResult<EmbeddedDocument> {
        let html_content = self.html_content.ok_or_else(|| WebPdfError::ValidationError {
            field: "html_content".to_string(),
            message: "HTML content is required".to_string(),
        })?;

        validate_string_input(&html_content, 1_000_000, "html_content")?;

        if let Some(ref css) = self.css_content {
            validate_string_input(css, 100_000, "css_content")?;
        }

        Ok(EmbeddedDocument {
            html_content,
            css_content: self.css_content,
            config: self.config,
            validation: self.validation,
        })
    }
}

/// Legacy embedded document configuration
#[derive(Debug, Clone)]
pub struct EmbeddedConfig {
    /// Viewport dimensions
    pub viewport: Viewport,
    /// Font family
    pub font_family: String,
    /// Font size
    pub font_size: f32,
    /// Page margins
    pub margins: Margins,
}

impl Default for EmbeddedConfig {
    fn default() -> Self {
        Self {
            viewport: Viewport::new(1024.0, 768.0),
            font_family: "system-ui".to_string(),
            font_size: 16.0,
            margins: Margins {
                top: 72.0,
                right: 72.0,
                bottom: 72.0,
                left: 72.0,
            },
        }
    }
}

/// Legacy validation settings
#[derive(Debug, Clone)]
pub struct ValidationSettings {
    /// Validation level
    pub level: ValidationLevel,
    /// Custom validation rules
    pub custom_rules: HashMap<String, bool>,
}

impl Default for ValidationSettings {
    fn default() -> Self {
        Self {
            level: ValidationLevel::Basic,
            custom_rules: HashMap::new(),
        }
    }
}

/// Legacy validation level enumeration
///
/// **DEPRECATED:** Validation is always enabled in the new architecture.
#[deprecated(since = "2.0.0", note = "Validation is always enabled in the new architecture")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationLevel {
    /// No validation
    None,
    /// Basic validation
    Basic,
    /// Strict validation
    Strict,
}

/// Legacy validation result
///
/// **DEPRECATED:** Use document processing metrics instead.
#[deprecated(since = "2.0.0", note = "Use document processing metrics instead")]
#[derive(Debug, Clone)]
pub struct ValidationResult {
    /// Whether validation passed
    pub is_valid: bool,
    /// List of validation issues
    pub issues: Vec<ValidationIssue>,
}

/// Legacy validation issue
///
/// **DEPRECATED:** Use document processing metrics instead.
#[deprecated(since = "2.0.0", note = "Use document processing metrics instead")]
#[derive(Debug, Clone)]
pub struct ValidationIssue {
    /// Issue severity
    pub severity: IssueSeverity,
    /// Issue message
    pub message: String,
    /// Location in source (if known)
    pub location: Option<SourceLocation>,
    /// Suggested fix
    pub suggestion: Option<String>,
}

/// Legacy issue severity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueSeverity {
    /// Error that prevents processing
    Error,
    /// Warning that may cause issues
    Warning,
    /// Informational message
    Info,
}

/// Legacy source location
#[derive(Debug, Clone)]
pub struct SourceLocation {
    /// Line number
    pub line: usize,
    /// Column number
    pub column: usize,
    /// Source file (if applicable)
    pub file: Option<String>,
}

/// Legacy document metadata
///
/// **DEPRECATED:** Use document processing metrics instead.
#[deprecated(since = "2.0.0", note = "Use document processing metrics instead")]
#[derive(Debug, Clone)]
pub struct DocumentMetadata {
    /// HTML content size in bytes
    pub html_size: usize,
    /// CSS content size in bytes
    pub css_size: usize,
    /// Estimated number of pages
    pub estimated_pages: usize,
    /// Whether document has CSS
    pub has_css: bool,
    /// Font family used
    pub font_family: String,
    /// Viewport dimensions
    pub viewport: Viewport,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(deprecated)]
    fn test_legacy_embedded_document() {
        let doc = EmbeddedDocument::from_html_css("<h1>Test</h1>", Some("h1 { color: red; }"))
            .expect("Failed to create embedded document");
        
        let _pdf = doc.render().expect("Failed to render document");
        let validation = doc.validate().expect("Failed to validate document");
        assert!(validation.is_valid);
        
        let metadata = doc.metadata();
        assert!(metadata.html_size > 0);
        assert!(metadata.has_css);
    }

    #[test]
    #[allow(deprecated)]
    fn test_legacy_embedded_document_builder() {
        let doc = EmbeddedDocumentBuilder::new()
            .html("<h1>Test</h1>")
            .css("h1 { color: blue; }")
            .viewport(800.0, 600.0)
            .font_family("Arial")
            .font_size(14.0)
            .margins(36.0, 36.0, 36.0, 36.0)
            .validate(true)
            .build()
            .expect("Failed to build embedded document");

        let _pdf = doc.render().expect("Failed to render document");
    }

    #[test]
    #[allow(deprecated)]
    fn test_legacy_validation() {
        let doc = EmbeddedDocument::from_html_css("", None)
            .expect("Failed to create document");
        
        let validation = doc.validate().expect("Failed to validate");
        assert!(!validation.is_valid);
        assert!(!validation.issues.is_empty());
    }

    #[test]
    #[allow(deprecated)]
    fn test_legacy_configuration() {
        let mut doc = EmbeddedDocument::from_html_css("<h1>Test</h1>", None)
            .expect("Failed to create document");
        
        doc.set_viewport(1200.0, 800.0);
        doc.set_font("Arial", 18.0);
        doc.set_validation(ValidationLevel::Strict);
        
        let metadata = doc.metadata();
        assert_eq!(metadata.viewport.width, 1200.0);
        assert_eq!(metadata.viewport.height, 800.0);
        assert_eq!(metadata.font_family, "Arial");
    }
}