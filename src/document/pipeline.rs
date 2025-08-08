//! # Document Processing Pipeline
//!
//! This module provides the main document processing pipeline that orchestrates
//! the parser → style → layout → render workflow. It handles stage management,
//! error recovery, and performance optimization.

use crate::parser::{HtmlParser, CssParser, ParsedDocument, Stylesheet};
use crate::style::{StyleEngine, ComputedStyleSet};
use crate::layout::{LayoutEngine, LayoutTree, Viewport};
use crate::render::RenderEngine;
use crate::utils::{WebPdfError, WebPdfResult, Config, config::{ParserConfig, StyleConfig, LayoutConfig, RenderConfig}};
use std::time::{Duration, Instant};
use std::collections::HashMap;

/// Main document processing pipeline
#[derive(Debug)]
pub struct DocumentPipeline {
    /// HTML parser for DOM tree construction
    html_parser: HtmlParser,
    /// CSS parser for stylesheet processing
    css_parser: CssParser,
    /// Style engine for CSS cascade and computed styles
    style_engine: StyleEngine,
    /// Layout engine for layout tree computation
    layout_engine: LayoutEngine,
    /// Render engine for PDF generation
    render_engine: RenderEngine,
    /// Pipeline configuration
    config: PipelineConfig,
    /// Performance metrics
    metrics: PipelineMetrics,
    /// Current pipeline state
    state: PipelineState,
}

/// Configuration for the document pipeline
#[derive(Debug, Clone)]
pub struct PipelineConfig {
    /// Parser configuration
    pub parser: ParserConfig,
    /// Style computation configuration
    pub style: StyleConfig,
    /// Layout computation configuration
    pub layout: LayoutConfig,
    /// Rendering configuration
    pub render: RenderConfig,
    /// Enable pipeline-level caching
    pub cache_enabled: bool,
    /// Maximum cache size in entries
    pub max_cache_size: usize,
}

/// Performance monitoring levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerformanceLevel {
    /// No performance monitoring
    None,
    /// Basic timing information
    Basic,
    /// Detailed stage-by-stage metrics
    Detailed,
    /// Full profiling with memory tracking
    Full,
}

/// Current state of the pipeline
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineState {
    /// Current processing stage
    pub stage: ProcessingStage,
    /// Number of documents processed
    pub documents_processed: u64,
    /// Current document ID being processed
    pub current_document_id: Option<String>,
    /// Stage start time for performance tracking
    pub stage_start_time: Option<Instant>,
}

/// Pipeline processing stages
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProcessingStage {
    /// Initial stage, ready to process
    Ready,
    /// Parsing HTML and CSS
    Parsing,
    /// Computing CSS cascade and styles
    Styling,
    /// Computing layout
    Layout,
    /// Rendering to PDF
    Rendering,
    /// Processing completed
    Complete,
    /// Error occurred, pipeline in recovery
    Error,
}

/// Complete pipeline processing result
pub struct PipelineResult {
    /// Generated PDF bytes
    pub pdf_bytes: Vec<u8>,
    /// Processing metrics
    pub metrics: StageMetrics,
    /// Processing timestamp
    pub timestamp: Instant,
}

/// Performance metrics for individual stages
#[derive(Debug, Clone)]
pub struct StageMetrics {
    /// Time spent in parsing stage
    pub parsing_time: Duration,
    /// Time spent in styling stage
    pub styling_time: Duration,
    /// Time spent in layout stage
    pub layout_time: Duration,
    /// Time spent in rendering stage
    pub rendering_time: Duration,
    /// Total processing time
    pub total_time: Duration,
    /// Memory usage at each stage
    pub memory_usage: HashMap<ProcessingStage, usize>,
}

/// Overall pipeline performance metrics
#[derive(Debug, Clone, Default)]
pub struct PipelineMetrics {
    /// Total documents processed
    pub total_documents: u64,
    /// Total processing time across all documents
    pub total_processing_time: Duration,
    /// Average processing time per document
    pub avg_processing_time: Duration,
    /// Cache hit rate
    pub cache_hit_rate: f64,
    /// Error rate
    pub error_rate: f64,
    /// Stage-specific metrics
    pub stage_times: HashMap<ProcessingStage, Duration>,
    /// Performance breakdown
    pub performance_breakdown: StageBreakdown,
}

/// Performance breakdown by stage
#[derive(Debug, Clone, Default)]
pub struct StageBreakdown {
    /// Parsing stage statistics
    pub parsing: StageStats,
    /// Styling stage statistics
    pub styling: StageStats,
    /// Layout stage statistics
    pub layout: StageStats,
    /// Rendering stage statistics
    pub rendering: StageStats,
}

/// Statistics for individual stages
#[derive(Debug, Clone, Default)]
pub struct StageStats {
    /// Average time for this stage
    pub avg_time: Duration,
    /// Minimum time for this stage
    pub min_time: Duration,
    /// Maximum time for this stage
    pub max_time: Duration,
    /// Number of times this stage was executed
    pub executions: u64,
    /// Error count for this stage
    pub errors: u64,
}

impl DocumentPipeline {
    /// Create a new document processing pipeline
    pub fn new(config: Config) -> WebPdfResult<Self> {
        let pipeline_config = PipelineConfig::from_config(config)?;
        
        // Initialize parsers
        let html_parser = HtmlParser::new(pipeline_config.parser.clone());
        let css_parser = CssParser::new(pipeline_config.parser.clone());
        
        // Initialize engines
        let style_engine = StyleEngine::new(pipeline_config.style.clone());
        let layout_engine = LayoutEngine::new(pipeline_config.layout.clone());
        let render_engine = RenderEngine::with_krilla_backend(pipeline_config.render.clone())?;
        
        Ok(Self {
            html_parser,
            css_parser,
            style_engine,
            layout_engine,
            render_engine,
            config: pipeline_config,
            metrics: PipelineMetrics::default(),
            state: PipelineState::new(),
        })
    }

    /// Process a complete HTML document to PDF
    pub fn process_document(
        &mut self,
        html_content: &str,
        css_content: Option<&str>,
    ) -> WebPdfResult<Vec<u8>> {
        let total_start = Instant::now();
        
        // Stage 1: Parsing
        let (parsed_document, stylesheets) = self.execute_parsing_stage(html_content, css_content)?;
        
        // Stage 2: Styling
        let computed_styles = self.execute_styling_stage(&parsed_document, &stylesheets)?;
        
        // Stage 3: Layout
        let layout_tree = self.execute_layout_stage(&parsed_document, &computed_styles)?;
        
        // Stage 4: Rendering
        let pdf_bytes = self.execute_rendering_stage(&layout_tree, &computed_styles)?;
        
        let total_time = total_start.elapsed();
        
        // Update metrics
        self.metrics.total_documents += 1;
        self.metrics.total_processing_time += total_time;
        
        if self.metrics.total_documents > 0 {
            self.metrics.avg_processing_time = 
                self.metrics.total_processing_time / self.metrics.total_documents as u32;
        }
        
        self.state.stage = ProcessingStage::Complete;
        
        Ok(pdf_bytes)
    }

    /// Process document with custom viewport
    pub fn process_document_with_viewport(
        &mut self,
        html_content: &str,
        css_content: Option<&str>,
        viewport: Viewport,
    ) -> WebPdfResult<Vec<u8>> {
        // Temporarily update layout config
        let original_viewport = (
            self.config.layout.viewport_width,
            self.config.layout.viewport_height,
        );
        
        self.config.layout.viewport_width = viewport.width;
        self.config.layout.viewport_height = viewport.height;
        
        let result = self.process_document(html_content, css_content);
        
        // Restore original viewport
        self.config.layout.viewport_width = original_viewport.0;
        self.config.layout.viewport_height = original_viewport.1;
        
        result
    }

    /// Get current pipeline metrics
    pub fn metrics(&self) -> &PipelineMetrics {
        &self.metrics
    }

    /// Get current pipeline state
    pub fn state(&self) -> &PipelineState {
        &self.state
    }

    /// Clear pipeline cache
    pub fn clear_cache(&mut self) {
        // Clear any internal caches
        self.style_engine.clear_cache();
    }

    /// Reset pipeline metrics
    pub fn reset_metrics(&mut self) {
        self.metrics = PipelineMetrics::default();
    }

    // Private implementation methods

    fn execute_parsing_stage(
        &mut self,
        html_content: &str,
        css_content: Option<&str>,
    ) -> WebPdfResult<(ParsedDocument, Vec<Stylesheet>)> {
        self.transition_to_stage(ProcessingStage::Parsing);
        
        // Parse HTML
        let parsed_document = self.html_parser.parse_document(html_content)
            .map_err(|e| WebPdfError::ConfigError {
                field: "html_parsing".to_string(),
                message: format!("HTML parsing failed: {}", e),
            })?;
        
        // Parse CSS
        let mut stylesheets = parsed_document.stylesheets.clone();
        if let Some(css) = css_content {
            let additional_stylesheet = self.css_parser.parse_stylesheet(css)
                .map_err(|e| WebPdfError::ConfigError {
                    field: "css_parsing".to_string(),
                    message: format!("CSS parsing failed: {}", e),
                })?;
            stylesheets.push(additional_stylesheet);
        }
        
        Ok((parsed_document, stylesheets))
    }

    fn execute_styling_stage(
        &mut self,
        parsed_document: &ParsedDocument,
        stylesheets: &[Stylesheet],
    ) -> WebPdfResult<ComputedStyleSet> {
        self.transition_to_stage(ProcessingStage::Styling);
        
        self.style_engine.compute_styles(parsed_document, stylesheets)
            .map_err(|e| WebPdfError::StyleCascadeError {
                message: format!("Style computation failed: {}", e),
            })
    }

    fn execute_layout_stage(
        &mut self,
        parsed_document: &ParsedDocument,
        computed_styles: &ComputedStyleSet,
    ) -> WebPdfResult<LayoutTree> {
        self.transition_to_stage(ProcessingStage::Layout);
        
        let viewport = Viewport::new(
            self.config.layout.viewport_width,
            self.config.layout.viewport_height,
        );
        
        let mut layout_tree = self.layout_engine.build_layout_tree(parsed_document, computed_styles)
            .map_err(|e| WebPdfError::LayoutError {
                message: format!("Layout tree construction failed: {}", e),
            })?;
        
        self.layout_engine.compute_layout(&mut layout_tree, viewport)
            .map_err(|e| WebPdfError::LayoutError {
                message: format!("Layout computation failed: {}", e),
            })?;
        
        Ok(layout_tree)
    }

    fn execute_rendering_stage(
        &mut self,
        layout_tree: &LayoutTree,
        computed_styles: &ComputedStyleSet,
    ) -> WebPdfResult<Vec<u8>> {
        self.transition_to_stage(ProcessingStage::Rendering);
        
        self.render_engine.render_to_pdf(layout_tree, computed_styles)
            .map_err(|e| WebPdfError::RenderError {
                message: format!("PDF rendering failed: {}", e),
            })
    }

    fn transition_to_stage(&mut self, stage: ProcessingStage) {
        self.state.stage = stage;
        self.state.stage_start_time = Some(Instant::now());
    }
}

impl PipelineConfig {
    /// Create pipeline configuration from main config
    pub fn from_config(config: Config) -> WebPdfResult<Self> {
        Ok(Self {
            parser: config.parser,
            style: config.style,
            layout: config.layout,
            render: config.render,
            cache_enabled: true,
            max_cache_size: 100,
        })
    }
}

impl PipelineState {
    fn new() -> Self {
        Self {
            stage: ProcessingStage::Ready,
            documents_processed: 0,
            current_document_id: None,
            stage_start_time: None,
        }
    }
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self {
            parser: ParserConfig::default(),
            style: StyleConfig::default(),
            layout: LayoutConfig::default(),
            render: RenderConfig::default(),
            cache_enabled: true,
            max_cache_size: 100,
        }
    }
}


impl Default for StageMetrics {
    fn default() -> Self {
        Self {
            parsing_time: Duration::ZERO,
            styling_time: Duration::ZERO,
            layout_time: Duration::ZERO,
            rendering_time: Duration::ZERO,
            total_time: Duration::ZERO,
            memory_usage: HashMap::new(),
        }
    }
}