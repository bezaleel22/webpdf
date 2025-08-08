//! # Legacy Core Module Compatibility
//!
//! This module provides backward compatibility for legacy core APIs while internally
//! mapping to the new DocumentPipeline and DocumentBuilder architecture.
//!
//! ## Migration Guide
//!
//! ### Legacy API → New API
//!
//! ```rust
//! // OLD (deprecated)
//! use webpdf::legacy_compat::core::{Document, Pipeline};
//! let mut doc = Document::new()?;
//! let pdf = doc.process_html("<h1>Hello</h1>")?;
//!
//! // NEW (recommended)
//! use webpdf::{DocumentProcessor, DocumentBuilder};
//! let mut processor = DocumentProcessor::new()?;
//! let pdf = processor.html_to_pdf("<h1>Hello</h1>")?;
//! // OR
//! let pdf = DocumentBuilder::new().html("<h1>Hello</h1>").build()?;
//! ```

use crate::document::{DocumentPipeline, DocumentProcessor};
use crate::document::api::{DocumentBuilder, Margins};
use crate::layout::Viewport;
use crate::utils::{WebPdfError, WebPdfResult, Config, ConfigBuilder};
use std::path::Path;

/// Legacy Document processor for backward compatibility
///
/// **DEPRECATED:** Use [`DocumentProcessor`] or [`DocumentBuilder`] instead.
/// 
/// This provides a compatibility layer for legacy Document APIs.
#[deprecated(since = "2.0.0", note = "Use DocumentProcessor or DocumentBuilder instead")]
pub struct Document {
    /// Internal document processor
    processor: DocumentProcessor,
}

impl Document {
    /// Create a new document with default configuration
    ///
    /// **DEPRECATED:** Use [`DocumentProcessor::new()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentProcessor::new() instead")]
    pub fn new() -> WebPdfResult<Self> {
        let processor = DocumentProcessor::new()?;
        Ok(Self { processor })
    }

    /// Create a document with custom configuration
    ///
    /// **DEPRECATED:** Use [`DocumentProcessor::with_config()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentProcessor::with_config() instead")]
    pub fn with_config(config: Config) -> WebPdfResult<Self> {
        let processor = DocumentProcessor::with_config(config)?;
        Ok(Self { processor })
    }

    /// Process HTML content to PDF
    ///
    /// **DEPRECATED:** Use [`DocumentProcessor::html_to_pdf()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentProcessor::html_to_pdf() instead")]
    pub fn process_html(&mut self, html: &str) -> WebPdfResult<Vec<u8>> {
        self.processor.html_to_pdf(html)
    }

    /// Process HTML and CSS content to PDF
    ///
    /// **DEPRECATED:** Use [`DocumentProcessor::html_css_to_pdf()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentProcessor::html_css_to_pdf() instead")]
    pub fn process_html_css(&mut self, html: &str, css: &str) -> WebPdfResult<Vec<u8>> {
        self.processor.html_css_to_pdf(html, css)
    }

    /// Process HTML file to PDF
    ///
    /// **DEPRECATED:** Use [`DocumentProcessor::file_to_pdf()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentProcessor::file_to_pdf() instead")]
    pub fn process_file(&mut self, path: &Path) -> WebPdfResult<Vec<u8>> {
        self.processor.file_to_pdf(path)
    }

    /// Set viewport dimensions
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::viewport()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::viewport() instead")]
    pub fn set_viewport(&mut self, width: f32, height: f32) -> WebPdfResult<()> {
        // This is a limitation of the legacy API - we can't modify processor viewport after creation
        // Users should migrate to DocumentBuilder for this functionality
        Err(WebPdfError::ConfigError {
            field: "viewport".to_string(),
            message: "Viewport cannot be changed after Document creation. Use DocumentBuilder instead.".to_string(),
        })
    }

    /// Clear document cache
    ///
    /// **DEPRECATED:** Use [`DocumentProcessor::clear_cache()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentProcessor::clear_cache() instead")]
    pub fn clear_cache(&mut self) {
        self.processor.clear_cache();
    }
}

/// Legacy Pipeline processor for backward compatibility
///
/// **DEPRECATED:** Use [`DocumentPipeline`] or [`DocumentBuilder`] instead.
/// 
/// This provides a compatibility layer for legacy Pipeline APIs.
#[deprecated(since = "2.0.0", note = "Use DocumentPipeline or DocumentBuilder instead")]
pub struct Pipeline {
    /// Internal document pipeline
    pipeline: DocumentPipeline,
}

impl Pipeline {
    /// Create a new pipeline with default configuration
    ///
    /// **DEPRECATED:** Use [`DocumentPipeline::new()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentPipeline::new() instead")]
    pub fn new() -> WebPdfResult<Self> {
        let config = Config::default();
        let pipeline = DocumentPipeline::new(config)?;
        Ok(Self { pipeline })
    }

    /// Create a pipeline with custom configuration
    ///
    /// **DEPRECATED:** Use [`DocumentPipeline::new()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentPipeline::new() instead")]
    pub fn with_config(config: Config) -> WebPdfResult<Self> {
        let pipeline = DocumentPipeline::new(config)?;
        Ok(Self { pipeline })
    }

    /// Process document through the pipeline
    ///
    /// **DEPRECATED:** Use [`DocumentPipeline::process_document()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentPipeline::process_document() instead")]
    pub fn process(&mut self, html: &str, css: Option<&str>) -> WebPdfResult<Vec<u8>> {
        self.pipeline.process_document(html, css)
    }

    /// Reset pipeline state
    ///
    /// **DEPRECATED:** Use [`DocumentPipeline::clear_cache()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentPipeline::clear_cache() instead")]
    pub fn reset(&mut self) {
        self.pipeline.clear_cache();
    }
}

/// Legacy configuration builder for backward compatibility
///
/// **DEPRECATED:** Use [`Config::builder()`] instead.
/// 
/// This provides a compatibility layer for legacy configuration APIs.
#[deprecated(since = "2.0.0", note = "Use Config::builder() instead")]
pub struct LegacyConfigBuilder {
    /// Internal config builder
    builder: ConfigBuilder,
}

impl LegacyConfigBuilder {
    /// Create a new legacy config builder
    ///
    /// **DEPRECATED:** Use [`Config::builder()`] instead.
    #[deprecated(since = "2.0.0", note = "Use Config::builder() instead")]
    pub fn new() -> Self {
        Self {
            builder: Config::builder(),
        }
    }

    /// Set viewport dimensions
    ///
    /// **DEPRECATED:** Use [`Config::builder().viewport()`] instead.
    #[deprecated(since = "2.0.0", note = "Use Config::builder().viewport() instead")]
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.builder = self.builder.viewport(width, height);
        self
    }

    /// Set DPI
    ///
    /// **DEPRECATED:** Use [`Config::builder().dpi()`] instead.
    #[deprecated(since = "2.0.0", note = "Use Config::builder().dpi() instead")]
    pub fn dpi(mut self, dpi: f32) -> Self {
        self.builder = self.builder.dpi(dpi);
        self
    }

    /// Set default font
    ///
    /// **DEPRECATED:** Use [`Config::builder().default_font()`] instead.
    #[deprecated(since = "2.0.0", note = "Use Config::builder().default_font() instead")]
    pub fn default_font(mut self, font: &str) -> Self {
        self.builder = self.builder.default_font(font);
        self
    }

    /// Set font size
    ///
    /// **DEPRECATED:** Use [`Config::builder().font_size()`] instead.
    #[deprecated(since = "2.0.0", note = "Use Config::builder().font_size() instead")]
    pub fn font_size(mut self, size: f32) -> Self {
        self.builder = self.builder.font_size(size);
        self
    }

    /// Build the configuration
    ///
    /// **DEPRECATED:** Use [`Config::builder().build()`] instead.
    #[deprecated(since = "2.0.0", note = "Use Config::builder().build() instead")]
    pub fn build(self) -> WebPdfResult<Config> {
        self.builder.build()
    }
}

/// Legacy Config type alias for backward compatibility
///
/// **DEPRECATED:** Use [`Config`] directly instead.
#[deprecated(since = "2.0.0", note = "Use Config directly instead")]
pub type LegacyConfig = Config;

/// Convenience function for simple HTML to PDF conversion
///
/// **DEPRECATED:** Use [`DocumentBuilder::new().html().build()`] instead.
#[deprecated(since = "2.0.0", note = "Use DocumentBuilder::new().html().build() instead")]
pub fn html_to_pdf(html: &str) -> WebPdfResult<Vec<u8>> {
    DocumentBuilder::new()
        .html(html)
        .build()
}

/// Convenience function for HTML + CSS to PDF conversion
///
/// **DEPRECATED:** Use [`DocumentBuilder::new().html().css().build()`] instead.
#[deprecated(since = "2.0.0", note = "Use DocumentBuilder::new().html().css().build() instead")]
pub fn html_css_to_pdf(html: &str, css: &str) -> WebPdfResult<Vec<u8>> {
    DocumentBuilder::new()
        .html(html)
        .css(css)
        .build()
}

/// Legacy error type for backward compatibility
///
/// **DEPRECATED:** Use [`WebPdfError`] directly instead.
#[deprecated(since = "2.0.0", note = "Use WebPdfError directly instead")]
pub type DocumentError = WebPdfError;

/// Legacy result type for backward compatibility
///
/// **DEPRECATED:** Use [`WebPdfResult`] directly instead.
#[deprecated(since = "2.0.0", note = "Use WebPdfResult directly instead")]
pub type DocumentResult<T> = WebPdfResult<T>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(deprecated)]
    fn test_legacy_document_api() {
        let mut doc = Document::new().expect("Failed to create document");
        let _pdf = doc.process_html("<h1>Test</h1>").expect("Failed to process HTML");
    }

    #[test]
    #[allow(deprecated)]
    fn test_legacy_pipeline_api() {
        let mut pipeline = Pipeline::new().expect("Failed to create pipeline");
        let _pdf = pipeline.process("<h1>Test</h1>", None).expect("Failed to process");
    }

    #[test]
    #[allow(deprecated)]
    fn test_legacy_config_builder() {
        let config = LegacyConfigBuilder::new()
            .viewport(800.0, 600.0)
            .dpi(96.0)
            .default_font("Arial")
            .font_size(12.0)
            .build()
            .expect("Failed to build config");

        assert_eq!(config.layout.viewport_width, 800.0);
        assert_eq!(config.layout.viewport_height, 600.0);
        assert_eq!(config.render.dpi, 96.0);
    }

    #[test]
    #[allow(deprecated)]
    fn test_legacy_convenience_functions() {
        let _pdf = html_to_pdf("<h1>Test</h1>").expect("Failed to convert HTML");
        let _pdf = html_css_to_pdf("<h1>Test</h1>", "h1 { color: red; }")
            .expect("Failed to convert HTML+CSS");
    }

    #[test]
    #[allow(deprecated)]
    fn test_legacy_types() {
        let _error: DocumentError = WebPdfError::ConfigError {
            field: "test".to_string(),
            message: "test".to_string(),
        };
        let _result: DocumentResult<()> = Ok(());
    }
}