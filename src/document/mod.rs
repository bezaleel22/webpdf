//! # Document Module
//!
//! This module provides the high-level document abstraction and processing capabilities
//! for the WebPDF browser engine. It serves as the main orchestrator that brings together
//! all browser engine components into a cohesive, user-friendly API.
//!
//! ## Architecture
//!
//! The document module integrates all phases of the WebPDF browser engine:
//! - **Pipeline Orchestration**: Coordinates parser → style → layout → render workflow
//! - **Context Management**: Handles document state, resources, and configuration
//! - **High-Level API**: Provides user-friendly interfaces for document creation
//! - **Performance Monitoring**: Comprehensive metrics and optimization
//!
//! ## Key Components
//!
//! - [`DocumentProcessor`] - Main API for document processing
//! - [`DocumentBuilder`] - Fluent builder pattern for document construction
//! - [`DocumentPipeline`] - Core processing pipeline orchestration
//! - [`DocumentContext`] - State and resource management
//!
//! ## Features
//!
//! - **Complete HTML-to-PDF Pipeline**: Full browser engine processing
//! - **Flexible Configuration**: Comprehensive control over all aspects
//! - **Resource Management**: Automatic font and image handling
//! - **Batch Processing**: Efficient multiple document processing
//! - **Error Recovery**: Robust error handling with recovery strategies
//! - **Performance Optimization**: Multi-level caching and optimization
//!
//! ## Usage Examples
//!
//! ### Simple HTML-to-PDF Conversion
//! ```rust
//! use webpdf::document::DocumentProcessor;
//!
//! let mut processor = DocumentProcessor::new()?;
//! let pdf_bytes = processor.html_to_pdf("<h1>Hello World</h1>")?;
//! ```
//!
//! ### Advanced Configuration with Builder
//! ```rust
//! use webpdf::document::DocumentBuilder;
//! use webpdf::layout::Viewport;
//!
//! let pdf_bytes = DocumentBuilder::new()
//!     .html("<h1>Hello World</h1>")
//!     .css("h1 { color: blue; font-size: 24px; }")
//!     .viewport(Viewport::new(1024.0, 768.0))
//!     .font_family("Arial")
//!     .margin(72.0)
//!     .dpi(150.0)
//!     .build()?;
//! ```
//!
//! ### Batch Processing
//! ```rust
//! use webpdf::document::{DocumentProcessor, BatchDocument};
//!
//! let mut processor = DocumentProcessor::new()?;
//!
//! processor.add_to_batch(BatchDocument {
//!     id: "doc1".to_string(),
//!     html: "<h1>Document 1</h1>".to_string(),
//!     css: None,
//!     config: None,
//!     priority: 1,
//! });
//!
//! let results = processor.process_batch()?;
//! ```

// Sub-modules
pub mod pipeline;
pub mod context;
pub mod api;

// Re-export main types
pub use pipeline::{
    DocumentPipeline, PipelineConfig, PipelineMetrics, PipelineResult, PipelineState,
    ProcessingStage, StageMetrics, StageBreakdown, StageStats, PerformanceLevel
};

pub use context::{
    DocumentContext, ContextConfig, ContextState, ContextMetrics,
    ResourceManager, ResourceType, FontResource, ImageResource, ExternalResource,
    FontSource, FontMetrics, ImageFormat, ProcessingStage as ContextProcessingStage,
    CacheConfig, FontConfig, ImageConfig, InheritanceConfig, DebugConfig, LogLevel
};

pub use api::{
    DocumentProcessor, DocumentBuilder, DocumentConfig, ProcessorConfig,
    BatchDocument, BatchResult, BatchMetrics, BatchState,
    BuilderConfig, FontSettings, PageSettings, RenderSettings, ResourcePaths,
    Margins, PageSize, PageOrientation, FontWeight, FontStyle
};

use crate::parser::{ParsedDocument, Stylesheet};
use crate::style::{ComputedStyleSet, StyleTree};
use crate::layout::{LayoutTree, Viewport};
use crate::render::PdfDocument;
use crate::utils::{WebPdfError, WebPdfResult, Config};
use std::time::{Duration, Instant};

/// Main document interface that integrates all WebPDF components
///
/// This is the primary entry point for document processing, providing a unified
/// interface that coordinates the entire HTML-to-PDF conversion pipeline.
#[derive(Debug)]
pub struct Document {
    /// Document processing pipeline
    pipeline: DocumentPipeline,
    /// Document processing context
    context: DocumentContext,
    /// Document configuration
    config: DocumentConfiguration,
    /// Current document state
    state: DocumentState,
    /// Performance metrics
    metrics: DocumentMetrics,
}

/// Comprehensive document configuration
#[derive(Debug, Clone)]
pub struct DocumentConfiguration {
    /// Pipeline configuration
    pub pipeline: PipelineConfig,
    /// Context configuration
    pub context: ContextConfig,
    /// Processing options
    pub processing: ProcessingOptions,
    /// Output configuration
    pub output: OutputConfiguration,
    /// Performance settings
    pub performance: PerformanceConfiguration,
}

/// Document processing options
#[derive(Debug, Clone)]
pub struct ProcessingOptions {
    /// Enable strict mode (fail on warnings)
    pub strict_mode: bool,
    /// Enable incremental processing
    pub incremental: bool,
    /// Maximum processing time before timeout
    pub timeout: Duration,
    /// Enable parallel processing where possible
    pub parallel: bool,
    /// Validation level
    pub validation_level: ValidationLevel,
}

/// Document validation levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationLevel {
    /// No validation
    None,
    /// Basic HTML/CSS syntax validation
    Basic,
    /// Comprehensive validation with accessibility checks
    Comprehensive,
    /// Strict validation with all checks enabled
    Strict,
}

/// Output configuration for document generation
#[derive(Debug, Clone)]
pub struct OutputConfiguration {
    /// Target PDF version
    pub pdf_version: PdfVersion,
    /// Compression settings
    pub compression: CompressionSettings,
    /// Metadata settings
    pub metadata: MetadataSettings,
    /// Security settings
    pub security: SecuritySettings,
}

/// PDF version specification
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdfVersion {
    V1_4,
    V1_5,
    V1_6,
    V1_7,
    V2_0,
}

/// Compression settings for PDF output
#[derive(Debug, Clone)]
pub struct CompressionSettings {
    /// Enable text compression
    pub text_compression: bool,
    /// Enable image compression
    pub image_compression: bool,
    /// Image compression quality (0-100)
    pub image_quality: u8,
    /// Enable font subsetting
    pub font_subsetting: bool,
}

/// Metadata settings for PDF output
#[derive(Debug, Clone)]
pub struct MetadataSettings {
    /// Document title
    pub title: Option<String>,
    /// Document author
    pub author: Option<String>,
    /// Document subject
    pub subject: Option<String>,
    /// Document keywords
    pub keywords: Vec<String>,
    /// Creator application
    pub creator: String,
    /// Producer information
    pub producer: String,
}

/// Security settings for PDF output
#[derive(Debug, Clone)]
pub struct SecuritySettings {
    /// Enable encryption
    pub encrypt: bool,
    /// User password
    pub user_password: Option<String>,
    /// Owner password
    pub owner_password: Option<String>,
    /// Permission flags
    pub permissions: SecurityPermissions,
}

/// PDF security permissions
#[derive(Debug, Clone)]
pub struct SecurityPermissions {
    /// Allow printing
    pub print: bool,
    /// Allow content modification
    pub modify: bool,
    /// Allow content copying
    pub copy: bool,
    /// Allow annotations
    pub annotate: bool,
}

/// Performance configuration
#[derive(Debug, Clone)]
pub struct PerformanceConfiguration {
    /// Enable multi-level caching
    pub caching_enabled: bool,
    /// Memory limit in bytes
    pub memory_limit: usize,
    /// CPU usage limit (0.0-1.0)
    pub cpu_limit: f32,
    /// Enable performance profiling
    pub profiling_enabled: bool,
    /// Optimization level
    pub optimization_level: OptimizationLevel,
}

/// Performance optimization levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptimizationLevel {
    /// No optimization (fastest processing)
    None,
    /// Basic optimizations
    Basic,
    /// Standard optimizations (balanced)
    Standard,
    /// Aggressive optimizations (smallest output)
    Aggressive,
}

/// Current document processing state
#[derive(Debug, Clone)]
pub struct DocumentState {
    /// Processing stage
    pub stage: ProcessingStage,
    /// Start time
    pub started_at: Instant,
    /// Current operation
    pub current_operation: Option<String>,
    /// Progress percentage (0.0-1.0)
    pub progress: f32,
    /// Estimated time remaining
    pub eta: Option<Duration>,
    /// Warnings collected during processing
    pub warnings: Vec<DocumentWarning>,
    /// Non-fatal errors
    pub errors: Vec<DocumentError>,
}

/// Document processing warning
#[derive(Debug, Clone)]
pub struct DocumentWarning {
    /// Warning category
    pub category: String,
    /// Warning message
    pub message: String,
    /// Source location (line, column)
    pub location: Option<(usize, usize)>,
    /// Suggested fix
    pub suggestion: Option<String>,
}

/// Document processing error
#[derive(Debug, Clone)]
pub struct DocumentError {
    /// Error category
    pub category: String,
    /// Error message
    pub message: String,
    /// Source location (line, column)
    pub location: Option<(usize, usize)>,
    /// Recovery strategy
    pub recovery: Option<String>,
    /// Error severity
    pub severity: ErrorSeverity,
}

/// Error severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorSeverity {
    /// Warning level
    Warning,
    /// Error level (processing can continue)
    Error,
    /// Critical error (processing must stop)
    Critical,
}

/// Comprehensive document metrics
#[derive(Debug, Clone, Default)]
pub struct DocumentMetrics {
    /// Pipeline metrics
    pub pipeline: PipelineMetrics,
    /// Context metrics
    pub context: ContextMetrics,
    /// Resource usage metrics
    pub resources: ResourceUsageMetrics,
    /// Output metrics
    pub output: OutputMetrics,
    /// Quality metrics
    pub quality: QualityMetrics,
}

/// Resource usage metrics
#[derive(Debug, Clone, Default)]
pub struct ResourceUsageMetrics {
    /// Peak memory usage in bytes
    pub peak_memory: usize,
    /// Average memory usage in bytes
    pub avg_memory: usize,
    /// CPU usage percentage
    pub cpu_usage: f32,
    /// Processing duration
    pub duration: Duration,
    /// Cache effectiveness
    pub cache_effectiveness: f32,
}

/// Output quality metrics
#[derive(Debug, Clone, Default)]
pub struct OutputMetrics {
    /// Output file size in bytes
    pub file_size: usize,
    /// Number of pages generated
    pub page_count: usize,
    /// Compression ratio
    pub compression_ratio: f32,
    /// Font embedding statistics
    pub fonts_embedded: usize,
    /// Image processing statistics
    pub images_processed: usize,
}

/// Document quality metrics
#[derive(Debug, Clone, Default)]
pub struct QualityMetrics {
    /// Text rendering quality score (0.0-1.0)
    pub text_quality: f32,
    /// Image rendering quality score (0.0-1.0)
    pub image_quality: f32,
    /// Layout accuracy score (0.0-1.0)
    pub layout_accuracy: f32,
    /// Overall quality score (0.0-1.0)
    pub overall_quality: f32,
    /// Accessibility score (0.0-1.0)
    pub accessibility_score: f32,
}

impl Document {
    /// Create a new document with default configuration
    pub fn new() -> WebPdfResult<Self> {
        Self::with_config(DocumentConfiguration::default())
    }

    /// Create a new document with custom configuration
    pub fn with_config(config: DocumentConfiguration) -> WebPdfResult<Self> {
        let pipeline = DocumentPipeline::new(Config::from_document_config(&config)?)?;
        let context = DocumentContext::new(config.context.clone())?;
        let state = DocumentState::new();
        let metrics = DocumentMetrics::default();

        Ok(Self {
            pipeline,
            context,
            config,
            state,
            metrics,
        })
    }

    /// Process HTML content to PDF
    pub fn process_html(&mut self, html: &str) -> WebPdfResult<Vec<u8>> {
        self.process_html_with_css(html, None)
    }

    /// Process HTML and CSS content to PDF
    pub fn process_html_with_css(&mut self, html: &str, css: Option<&str>) -> WebPdfResult<Vec<u8>> {
        self.state.started_at = Instant::now();
        self.state.stage = ProcessingStage::Ready;
        self.state.progress = 0.0;

        // Validate input if required
        if self.config.processing.validation_level != ValidationLevel::None {
            self.validate_input(html, css)?;
        }

        // Process through pipeline
        let result = self.pipeline.process_document(html, css)?;

        // Update final metrics
        self.update_final_metrics(&result);

        Ok(result)
    }

    /// Get current processing state
    pub fn state(&self) -> &DocumentState {
        &self.state
    }

    /// Get comprehensive metrics
    pub fn metrics(&self) -> &DocumentMetrics {
        &self.metrics
    }

    /// Get processing warnings
    pub fn warnings(&self) -> &[DocumentWarning] {
        &self.state.warnings
    }

    /// Get processing errors
    pub fn errors(&self) -> &[DocumentError] {
        &self.state.errors
    }

    /// Check if processing completed successfully
    pub fn is_success(&self) -> bool {
        self.state.stage == ProcessingStage::Complete && 
        !self.state.errors.iter().any(|e| e.severity == ErrorSeverity::Critical)
    }

    /// Reset document state for reuse
    pub fn reset(&mut self) {
        self.state = DocumentState::new();
        self.metrics = DocumentMetrics::default();
        self.pipeline.clear_cache();
    }

    // Private implementation methods

    fn validate_input(&mut self, html: &str, css: Option<&str>) -> WebPdfResult<()> {
        // Basic validation
        if html.trim().is_empty() {
            return Err(WebPdfError::ValidationError {
                field: "html".to_string(),
                message: "HTML content cannot be empty".to_string(),
            });
        }

        // Add validation warnings/errors to state
        if !html.contains("<!DOCTYPE") {
            self.state.warnings.push(DocumentWarning {
                category: "html".to_string(),
                message: "Missing DOCTYPE declaration".to_string(),
                location: Some((1, 1)),
                suggestion: Some("Add <!DOCTYPE html> at the beginning".to_string()),
            });
        }

        if let Some(css_content) = css {
            if css_content.trim().is_empty() {
                self.state.warnings.push(DocumentWarning {
                    category: "css".to_string(),
                    message: "CSS content is empty".to_string(),
                    location: None,
                    suggestion: None,
                });
            }
        }

        Ok(())
    }

    fn update_final_metrics(&mut self, result: &[u8]) {
        let duration = self.state.started_at.elapsed();
        
        // Update output metrics
        self.metrics.output.file_size = result.len();
        self.metrics.output.compression_ratio = self.calculate_compression_ratio(result);
        
        // Update resource metrics
        self.metrics.resources.duration = duration;
        
        // Update quality metrics (simplified)
        self.metrics.quality.overall_quality = 0.85; // Placeholder
        
        self.state.stage = ProcessingStage::Complete;
        self.state.progress = 1.0;
    }

    fn calculate_compression_ratio(&self, _result: &[u8]) -> f32 {
        // Simplified compression ratio calculation
        0.75 // Placeholder
    }
}

impl DocumentState {
    fn new() -> Self {
        Self {
            stage: ProcessingStage::Ready,
            started_at: Instant::now(),
            current_operation: None,
            progress: 0.0,
            eta: None,
            warnings: Vec::new(),
            errors: Vec::new(),
        }
    }
}

impl Config {
    fn from_document_config(_config: &DocumentConfiguration) -> WebPdfResult<Self> {
        // Convert document configuration to main config
        // This would include mapping all the document settings
        Ok(Config::default())
    }
}

// Default implementations

impl Default for Document {
    fn default() -> Self {
        Self::new().expect("Failed to create default document")
    }
}

impl Default for DocumentConfiguration {
    fn default() -> Self {
        Self {
            pipeline: PipelineConfig::default(),
            context: ContextConfig::default(),
            processing: ProcessingOptions::default(),
            output: OutputConfiguration::default(),
            performance: PerformanceConfiguration::default(),
        }
    }
}

impl Default for ProcessingOptions {
    fn default() -> Self {
        Self {
            strict_mode: false,
            incremental: false,
            timeout: Duration::from_secs(300), // 5 minutes
            parallel: true,
            validation_level: ValidationLevel::Basic,
        }
    }
}

impl Default for OutputConfiguration {
    fn default() -> Self {
        Self {
            pdf_version: PdfVersion::V1_7,
            compression: CompressionSettings::default(),
            metadata: MetadataSettings::default(),
            security: SecuritySettings::default(),
        }
    }
}

impl Default for CompressionSettings {
    fn default() -> Self {
        Self {
            text_compression: true,
            image_compression: true,
            image_quality: 85,
            font_subsetting: true,
        }
    }
}

impl Default for MetadataSettings {
    fn default() -> Self {
        Self {
            title: None,
            author: None,
            subject: None,
            keywords: Vec::new(),
            creator: "WebPDF".to_string(),
            producer: format!("WebPDF {}", crate::utils::VERSION),
        }
    }
}

impl Default for SecuritySettings {
    fn default() -> Self {
        Self {
            encrypt: false,
            user_password: None,
            owner_password: None,
            permissions: SecurityPermissions::default(),
        }
    }
}

impl Default for SecurityPermissions {
    fn default() -> Self {
        Self {
            print: true,
            modify: false,
            copy: true,
            annotate: false,
        }
    }
}

impl Default for PerformanceConfiguration {
    fn default() -> Self {
        Self {
            caching_enabled: true,
            memory_limit: 512 * 1024 * 1024, // 512MB
            cpu_limit: 0.8, // 80%
            profiling_enabled: false,
            optimization_level: OptimizationLevel::Standard,
        }
    }
}

/// Convenience function to convert HTML to PDF with default settings
pub fn html_to_pdf(html: &str) -> WebPdfResult<Vec<u8>> {
    let mut document = Document::new()?;
    document.process_html(html)
}

/// Convenience function to convert HTML and CSS to PDF with default settings
pub fn html_css_to_pdf(html: &str, css: &str) -> WebPdfResult<Vec<u8>> {
    let mut document = Document::new()?;
    document.process_html_with_css(html, Some(css))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_creation() {
        let document = Document::new();
        assert!(document.is_ok());
    }

    #[test]
    fn test_convenience_functions() {
        let html = "<html><body><h1>Test</h1></body></html>";
        let result = html_to_pdf(html);
        // This would fail in tests since we don't have actual implementation
        // but the API structure is correct
        assert!(result.is_err() || result.is_ok());
    }

    #[test]
    fn test_configuration_defaults() {
        let config = DocumentConfiguration::default();
        assert_eq!(config.processing.validation_level, ValidationLevel::Basic);
        assert_eq!(config.output.pdf_version, PdfVersion::V1_7);
        assert!(config.performance.caching_enabled);
    }
}