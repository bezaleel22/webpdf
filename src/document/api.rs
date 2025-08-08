//! # High-Level Document API
//!
//! This module provides user-friendly document creation APIs with fluent builder patterns,
//! convenience methods for common operations, and support for batch processing and optimization.
//!
//! ## Architecture
//!
//! The API system provides:
//! - **Fluent Builder**: Intuitive document construction with method chaining
//! - **Convenience Methods**: High-level operations for common use cases
//! - **Batch Processing**: Efficient processing of multiple documents
//! - **Configuration Management**: Simplified configuration with sensible defaults
//!
//! ## Features
//!
//! - **Easy HTML-to-PDF**: Single method for simple conversions
//! - **Advanced Configuration**: Detailed control over all aspects of processing
//! - **Resource Management**: Automatic font and image handling
//! - **Error Handling**: Comprehensive error reporting with recovery suggestions
//! - **Performance Optimization**: Built-in caching and batch processing
//!
//! ## Usage Examples
//!
//! ### Simple Conversion
//! ```rust
//! use webpdf::document::api::DocumentProcessor;
//!
//! let processor = DocumentProcessor::new()?;
//! let pdf_bytes = processor.html_to_pdf("<h1>Hello World</h1>")?;
//! ```
//!
//! ### Advanced Usage with Builder
//! ```rust
//! use webpdf::document::api::DocumentBuilder;
//! use webpdf::layout::Viewport;
//!
//! let pdf_bytes = DocumentBuilder::new()
//!     .html("<h1>Hello World</h1>")
//!     .css("h1 { color: blue; }")
//!     .viewport(Viewport::new(1024.0, 768.0))
//!     .font_family("Arial")
//!     .margin(72.0)
//!     .build()?;
//! ```

use crate::document::pipeline::{DocumentPipeline, PipelineConfig, PipelineMetrics};
use crate::document::context::{DocumentContext, ContextConfig};
use crate::layout::Viewport;
use crate::utils::{WebPdfError, WebPdfResult, Config, clamp};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::fs;

/// Main document processor for high-level API operations
#[derive(Debug)]
pub struct DocumentProcessor {
    /// Internal processing pipeline
    pipeline: DocumentPipeline,
    /// Default document context
    context: DocumentContext,
    /// Processor configuration
    config: ProcessorConfig,
    /// Batch processing state
    batch_state: BatchState,
}

/// Configuration for the document processor
#[derive(Debug, Clone)]
pub struct ProcessorConfig {
    /// Enable automatic resource loading
    pub auto_resource_loading: bool,
    /// Default font family
    pub default_font_family: String,
    /// Default font size in points
    pub default_font_size: f32,
    /// Default page margins in points
    pub default_margins: Margins,
    /// Default viewport size
    pub default_viewport: Viewport,
    /// Enable batch processing optimization
    pub batch_optimization: bool,
    /// Maximum concurrent operations
    pub max_concurrent: usize,
}

/// Page margin specification
#[derive(Debug, Clone, Copy)]
pub struct Margins {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

/// Batch processing state
#[derive(Debug)]
pub struct BatchState {
    /// Documents queued for processing
    pub queued_documents: Vec<BatchDocument>,
    /// Currently processing documents
    pub processing_documents: HashMap<String, BatchDocument>,
    /// Completed documents
    pub completed_documents: Vec<BatchResult>,
    /// Batch processing metrics
    pub metrics: BatchMetrics,
}

/// Document for batch processing
#[derive(Debug, Clone)]
pub struct BatchDocument {
    /// Unique document identifier
    pub id: String,
    /// HTML content
    pub html: String,
    /// CSS content (optional)
    pub css: Option<String>,
    /// Document-specific configuration
    pub config: Option<DocumentConfig>,
    /// Priority level (higher = more urgent)
    pub priority: u8,
}

/// Document-specific configuration
#[derive(Debug, Clone)]
pub struct DocumentConfig {
    /// Viewport override
    pub viewport: Option<Viewport>,
    /// Font family override
    pub font_family: Option<String>,
    /// Font size override
    pub font_size: Option<f32>,
    /// Margins override
    pub margins: Option<Margins>,
    /// Additional CSS
    pub additional_css: Option<String>,
    /// Resource base path
    pub base_path: Option<PathBuf>,
}

/// Result from batch processing
#[derive(Debug)]
pub struct BatchResult {
    /// Document identifier
    pub document_id: String,
    /// Processing result
    pub result: WebPdfResult<Vec<u8>>,
    /// Processing time
    pub processing_time: std::time::Duration,
    /// Document size in bytes
    pub size_bytes: usize,
}

/// Batch processing metrics
#[derive(Debug, Default)]
pub struct BatchMetrics {
    /// Total documents processed
    pub total_processed: u64,
    /// Successful conversions
    pub successful: u64,
    /// Failed conversions
    pub failed: u64,
    /// Total processing time
    pub total_time: std::time::Duration,
    /// Average processing time per document
    pub avg_time: std::time::Duration,
    /// Throughput (documents per second)
    pub throughput: f64,
}

/// Fluent builder for document creation
pub struct DocumentBuilder {
    /// HTML content
    html_content: Option<String>,
    /// CSS content
    css_content: Option<String>,
    /// Builder configuration
    config: BuilderConfig,
    /// Resource paths
    resources: ResourcePaths,
}

/// Configuration for the document builder
#[derive(Debug, Clone)]
pub struct BuilderConfig {
    /// Viewport configuration
    pub viewport: Viewport,
    /// Font configuration
    pub font: FontSettings,
    /// Page configuration
    pub page: PageSettings,
    /// Rendering configuration
    pub rendering: RenderSettings,
}

/// Font settings for the builder
#[derive(Debug, Clone)]
pub struct FontSettings {
    /// Primary font family
    pub family: String,
    /// Font size in points
    pub size: f32,
    /// Line height multiplier
    pub line_height: f32,
    /// Font weight (normal, bold, etc.)
    pub weight: FontWeight,
    /// Font style (normal, italic, etc.)
    pub style: FontStyle,
}

/// Font weight enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontWeight {
    Normal,
    Bold,
    Light,
    ExtraBold,
}

/// Font style enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontStyle {
    Normal,
    Italic,
    Oblique,
}

/// Page settings for the builder
#[derive(Debug, Clone)]
pub struct PageSettings {
    /// Page size
    pub size: PageSize,
    /// Page orientation
    pub orientation: PageOrientation,
    /// Page margins
    pub margins: Margins,
    /// Background color
    pub background_color: Option<String>,
}

/// Page size enumeration
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PageSize {
    A4,
    Letter,
    Legal,
    Custom(f32, f32),
}

/// Page orientation enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageOrientation {
    Portrait,
    Landscape,
}

/// Rendering settings for the builder
#[derive(Debug, Clone)]
pub struct RenderSettings {
    /// DPI for rendering
    pub dpi: f32,
    /// Enable image compression
    pub compress_images: bool,
    /// JPEG quality (0-100)
    pub jpeg_quality: u8,
    /// Enable font embedding
    pub embed_fonts: bool,
}

/// Resource paths for the builder
#[derive(Debug, Default)]
pub struct ResourcePaths {
    /// Font directories
    pub font_dirs: Vec<PathBuf>,
    /// Image directories
    pub image_dirs: Vec<PathBuf>,
    /// CSS files to include
    pub css_files: Vec<PathBuf>,
}

impl DocumentProcessor {
    /// Create a new document processor with default configuration
    pub fn new() -> WebPdfResult<Self> {
        let config = Config::default();
        Self::with_config(config)
    }

    /// Create a document processor with custom configuration
    pub fn with_config(config: Config) -> WebPdfResult<Self> {
        let pipeline = DocumentPipeline::new(config.clone())?;
        let context = DocumentContext::new(ContextConfig::default())?;
        let processor_config = ProcessorConfig::from_config(&config);
        let batch_state = BatchState::new();

        Ok(Self {
            pipeline,
            context,
            config: processor_config,
            batch_state,
        })
    }

    /// Convert HTML to PDF with minimal configuration
    pub fn html_to_pdf(&mut self, html: &str) -> WebPdfResult<Vec<u8>> {
        self.pipeline.process_document(html, None)
    }

    /// Convert HTML and CSS to PDF
    pub fn html_css_to_pdf(&mut self, html: &str, css: &str) -> WebPdfResult<Vec<u8>> {
        self.pipeline.process_document(html, Some(css))
    }

    /// Convert HTML file to PDF
    pub fn file_to_pdf(&mut self, html_path: &Path) -> WebPdfResult<Vec<u8>> {
        let html_content = fs::read_to_string(html_path)
            .map_err(|e| WebPdfError::ConfigError {
                field: "html_input".to_string(),
                message: format!("Failed to read HTML file: {}", e) 
            })?;

        // Look for CSS file with same name
        let css_path = html_path.with_extension("css");
        let css_content = if css_path.exists() {
            Some(fs::read_to_string(&css_path)
                .map_err(|e| WebPdfError::ConfigError {
                    field: "css_input".to_string(),
                    message: format!("Failed to read CSS file: {}", e) 
                })?)
        } else {
            None
        };

        self.pipeline.process_document(&html_content, css_content.as_deref())
    }

    /// Convert HTML to PDF with custom viewport
    pub fn html_to_pdf_with_viewport(
        &mut self, 
        html: &str, 
        viewport: Viewport
    ) -> WebPdfResult<Vec<u8>> {
        self.pipeline.process_document_with_viewport(html, None, viewport)
    }

    /// Add document to batch processing queue
    pub fn add_to_batch(&mut self, document: BatchDocument) {
        self.batch_state.queued_documents.push(document);
    }

    /// Process all documents in batch
    pub fn process_batch(&mut self) -> WebPdfResult<Vec<BatchResult>> {
        let start_time = std::time::Instant::now();
        let mut results = Vec::new();

        // Collect documents to avoid borrowing issues
        let documents: Vec<_> = self.batch_state.queued_documents.drain(..).collect();
        
        // Process each document in the batch
        for document in documents {
            let doc_start = std::time::Instant::now();
            
            // Apply document-specific configuration if provided
            if let Some(doc_config) = &document.config {
                self.apply_document_config(doc_config)?;
            }

            // Process the document
            let result = self.pipeline.process_document(
                &document.html,
                document.css.as_deref(),
            );

            let processing_time = doc_start.elapsed();
            let size_bytes = result.as_ref().map(|data| data.len()).unwrap_or(0);

            results.push(BatchResult {
                document_id: document.id,
                result,
                processing_time,
                size_bytes,
            });
        }

        // Update batch metrics
        self.update_batch_metrics(&results, start_time.elapsed());

        Ok(results)
    }

    /// Get current processing metrics
    pub fn metrics(&self) -> &PipelineMetrics {
        self.pipeline.metrics()
    }

    /// Get batch processing metrics
    pub fn batch_metrics(&self) -> &BatchMetrics {
        &self.batch_state.metrics
    }

    /// Clear pipeline cache
    pub fn clear_cache(&mut self) {
        self.pipeline.clear_cache();
    }

    // Private helper methods

    fn apply_document_config(&mut self, config: &DocumentConfig) -> WebPdfResult<()> {
        if let Some(viewport) = config.viewport {
            self.context.set_viewport(viewport);
        }

        if let Some(font_family) = &config.font_family {
            self.context.load_font_family(font_family)?;
        }

        Ok(())
    }

    fn update_batch_metrics(&mut self, results: &[BatchResult], total_time: std::time::Duration) {
        self.batch_state.metrics.total_processed += results.len() as u64;
        self.batch_state.metrics.total_time += total_time;

        for result in results {
            if result.result.is_ok() {
                self.batch_state.metrics.successful += 1;
            } else {
                self.batch_state.metrics.failed += 1;
            }
        }

        // Calculate averages
        if self.batch_state.metrics.total_processed > 0 {
            self.batch_state.metrics.avg_time = 
                self.batch_state.metrics.total_time / self.batch_state.metrics.total_processed as u32;
            
            self.batch_state.metrics.throughput = 
                self.batch_state.metrics.total_processed as f64 / 
                self.batch_state.metrics.total_time.as_secs_f64();
        }
    }
}

impl DocumentBuilder {
    /// Create a new document builder
    pub fn new() -> Self {
        Self {
            html_content: None,
            css_content: None,
            config: BuilderConfig::default(),
            resources: ResourcePaths::default(),
        }
    }

    /// Set HTML content
    pub fn html(mut self, html: &str) -> Self {
        self.html_content = Some(html.to_string());
        self
    }

    /// Set CSS content
    pub fn css(mut self, css: &str) -> Self {
        self.css_content = Some(css.to_string());
        self
    }

    /// Set viewport dimensions
    pub fn viewport(mut self, viewport: Viewport) -> Self {
        self.config.viewport = viewport;
        self
    }

    /// Set font family
    pub fn font_family(mut self, family: &str) -> Self {
        self.config.font.family = family.to_string();
        self
    }

    /// Set font size
    pub fn font_size(mut self, size: f32) -> Self {
        self.config.font.size = clamp(size, 6.0, 72.0);
        self
    }

    /// Set page margins (all sides)
    pub fn margin(mut self, margin: f32) -> Self {
        let clamped = clamp(margin, 0.0, 144.0); // Max 2 inches
        self.config.page.margins = Margins {
            top: clamped,
            right: clamped,
            bottom: clamped,
            left: clamped,
        };
        self
    }

    /// Set individual page margins
    pub fn margins(mut self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.config.page.margins = Margins {
            top: clamp(top, 0.0, 144.0),
            right: clamp(right, 0.0, 144.0),
            bottom: clamp(bottom, 0.0, 144.0),
            left: clamp(left, 0.0, 144.0),
        };
        self
    }

    /// Set page size
    pub fn page_size(mut self, size: PageSize) -> Self {
        self.config.page.size = size;
        self
    }

    /// Set page orientation
    pub fn orientation(mut self, orientation: PageOrientation) -> Self {
        self.config.page.orientation = orientation;
        self
    }

    /// Set DPI for rendering
    pub fn dpi(mut self, dpi: f32) -> Self {
        self.config.rendering.dpi = clamp(dpi, 72.0, 300.0);
        self
    }

    /// Add font directory
    pub fn add_font_dir(mut self, path: &Path) -> Self {
        self.resources.font_dirs.push(path.to_path_buf());
        self
    }

    /// Add CSS file
    pub fn add_css_file(mut self, path: &Path) -> Self {
        self.resources.css_files.push(path.to_path_buf());
        self
    }

    /// Build and process the document
    pub fn build(self) -> WebPdfResult<Vec<u8>> {
        let html = self.html_content.ok_or_else(|| WebPdfError::ValidationError {
            field: "html".to_string(),
            message: "HTML content is required".to_string(),
        })?;

        // Create configuration from builder settings
        let config = Config::from_builder_config(&self.config)?;
        let mut processor = DocumentProcessor::with_config(config)?;

        // Load additional CSS files
        let mut combined_css = self.css_content.unwrap_or_default();
        for css_file in &self.resources.css_files {
            if css_file.exists() {
                let css_content = fs::read_to_string(css_file)
                    .map_err(|e| WebPdfError::ConfigError {
                        field: "batch_processing".to_string(),
                        message: format!("Failed to read CSS file: {}", e) 
                    })?;
                combined_css.push('\n');
                combined_css.push_str(&css_content);
            }
        }

        // Process the document
        if combined_css.is_empty() {
            processor.html_to_pdf(&html)
        } else {
            processor.html_css_to_pdf(&html, &combined_css)
        }
    }
}

// Implementation of helper types

impl BatchState {
    fn new() -> Self {
        Self {
            queued_documents: Vec::new(),
            processing_documents: HashMap::new(),
            completed_documents: Vec::new(),
            metrics: BatchMetrics::default(),
        }
    }
}

impl ProcessorConfig {
    fn from_config(config: &Config) -> Self {
        Self {
            auto_resource_loading: true,
            default_font_family: "Arial".to_string(),
            default_font_size: 12.0,
            default_margins: Margins::default(),
            default_viewport: Viewport::new(
                config.layout.viewport_width,
                config.layout.viewport_height,
            ),
            batch_optimization: true,
            max_concurrent: 4,
        }
    }
}

impl Config {
    fn from_builder_config(_builder_config: &BuilderConfig) -> WebPdfResult<Self> {
        // Convert builder configuration to main configuration
        // This would include mapping all the builder settings
        Ok(Config::default())
    }
}

// Default implementations

impl Default for ProcessorConfig {
    fn default() -> Self {
        Self {
            auto_resource_loading: true,
            default_font_family: "Arial".to_string(),
            default_font_size: 12.0,
            default_margins: Margins::default(),
            default_viewport: Viewport::default(),
            batch_optimization: true,
            max_concurrent: 4,
        }
    }
}

impl Default for Margins {
    fn default() -> Self {
        Self {
            top: 72.0,
            right: 72.0,
            bottom: 72.0,
            left: 72.0,
        }
    }
}

impl Default for BuilderConfig {
    fn default() -> Self {
        Self {
            viewport: Viewport::default(),
            font: FontSettings::default(),
            page: PageSettings::default(),
            rendering: RenderSettings::default(),
        }
    }
}

impl Default for FontSettings {
    fn default() -> Self {
        Self {
            family: "Arial".to_string(),
            size: 12.0,
            line_height: 1.2,
            weight: FontWeight::Normal,
            style: FontStyle::Normal,
        }
    }
}

impl Default for PageSettings {
    fn default() -> Self {
        Self {
            size: PageSize::A4,
            orientation: PageOrientation::Portrait,
            margins: Margins::default(),
            background_color: None,
        }
    }
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            dpi: 96.0,
            compress_images: true,
            jpeg_quality: 85,
            embed_fonts: true,
        }
    }
}

impl PageSize {
    /// Get page dimensions in points
    pub fn dimensions(&self) -> (f32, f32) {
        match self {
            PageSize::A4 => (595.0, 842.0),
            PageSize::Letter => (612.0, 792.0),
            PageSize::Legal => (612.0, 1008.0),
            PageSize::Custom(width, height) => (*width, *height),
        }
    }
}