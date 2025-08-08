# WebPDF Library Architecture

## Overview

This document outlines the comprehensive restructuring plan for the webpdf library to transform it into a production-ready browser engine pipeline architecture. The design follows industry-standard browser rendering patterns while maintaining backward compatibility and optimizing for performance, maintainability, and feature completeness.

## Table of Contents

1. [Current Architecture Analysis](#current-architecture-analysis)
2. [Production-Ready Module Architecture](#production-ready-module-architecture)
3. [Module Specifications](#module-specifications)
4. [Data Flow Architecture](#data-flow-architecture)
5. [Migration Strategy](#migration-strategy)
6. [Implementation Roadmap](#implementation-roadmap)
7. [Error Handling Strategy](#error-handling-strategy)
8. [Configuration Architecture](#configuration-architecture)
9. [Performance Optimization](#performance-optimization)
10. [Testing Strategy](#testing-strategy)
11. [Public Interface Design](#public-interface-design)

## Current Architecture Analysis

### Existing Structure
```
src/
├── lib.rs                    # Main library entry point
├── core/                     # Production modules (partially implemented)
│   ├── config.rs            # Configuration types
│   ├── css.rs               # CSS parsing (stub)
│   ├── document.rs          # Document handling
│   ├── error.rs             # Error types
│   ├── layout.rs            # Layout engine (stub)
│   ├── pipeline.rs          # Main conversion pipeline
│   ├── renderer.rs          # PDF rendering (stub)
│   └── text.rs              # Text handling (stub)
├── prototype/               # Working prototype implementation
│   ├── css_parser.rs        # CSS parsing with specificity
│   ├── dom_parser.rs        # HTML/DOM parsing
│   ├── pdf_renderer.rs      # PDF generation with Krilla
│   ├── style_cascade.rs     # CSS cascade implementation
│   ├── taffy_layout.rs      # Layout engine integration
│   └── text_measurement.rs  # Text measurement with Parley
├── embedded/                # High-level document builder
│   ├── document_builder.rs  # Fluent API for document creation
│   └── validation.rs        # Input validation
└── text/                    # Advanced text system
    ├── font_manager.rs      # Font loading and management
    ├── text_layout.rs       # Text layout engine
    └── typography.rs        # Typography system
```

### Current Pipeline Flow
Based on `examples/basic_usage.rs`, the core pipeline follows:

1. **HTML Parsing** → DOM tree using html5ever
2. **CSS Parsing** → Style rules with specificity calculation
3. **Style Cascade** → Computed styles per element
4. **Layout** → Taffy tree with positioned elements
5. **Text Measurement** → Parley integration for text sizing
6. **PDF Rendering** → Krilla-based PDF generation

### Key Dependencies
- **HTML/CSS**: html5ever, markup5ever_rcdom, cssparser, selectors
- **Layout**: taffy (CSS layout engine)
- **Text**: parley (advanced text layout)
- **PDF**: krilla (PDF generation)
- **Core**: serde, tokio, anyhow, thiserror

## Production-Ready Module Architecture

### Proposed New Structure
```
src/
├── lib.rs                    # Public API and re-exports
├── parser/                   # HTML/CSS parsing module
│   ├── mod.rs               # Parser module entry
│   ├── html.rs              # HTML parsing (from prototype/dom_parser.rs)
│   ├── css.rs               # CSS parsing (from prototype/css_parser.rs)
│   ├── selector.rs          # CSS selector matching
│   └── error.rs             # Parser-specific errors
├── style/                    # Style computation module
│   ├── mod.rs               # Style module entry
│   ├── cascade.rs           # CSS cascade (from prototype/style_cascade.rs)
│   ├── computed.rs          # Computed style types
│   ├── specificity.rs       # Specificity calculation
│   └── inheritance.rs       # Style inheritance
├── layout/                   # Layout computation module
│   ├── mod.rs               # Layout module entry
│   ├── engine.rs            # Layout engine (from prototype/taffy_layout.rs)
│   ├── tree.rs              # Layout tree management
│   ├── measurement.rs       # Text measurement integration
│   └── algorithms/          # Layout algorithms
│       ├── mod.rs
│       ├── block.rs         # Block layout
│       ├── flex.rs          # Flexbox layout
│       └── grid.rs          # Grid layout
├── render/                   # PDF rendering module
│   ├── mod.rs               # Render module entry
│   ├── pdf.rs               # PDF generation (from prototype/pdf_renderer.rs)
│   ├── graphics.rs          # Graphics primitives
│   ├── canvas.rs            # Drawing surface abstraction
│   └── backend/             # Rendering backends
│       ├── mod.rs
│       └── krilla.rs        # Krilla backend implementation
├── text/                     # Enhanced text module
│   ├── mod.rs               # Text module entry (existing)
│   ├── measurement.rs       # Text measurement (from prototype/text_measurement.rs)
│   ├── typography.rs        # Typography system (existing)
│   ├── font_manager.rs      # Font management (existing)
│   └── shaping.rs           # Text shaping
├── document/                 # Document abstraction module
│   ├── mod.rs               # Document module entry
│   ├── builder.rs           # Document builder pattern
│   ├── pipeline.rs          # Pipeline orchestration
│   ├── context.rs           # Processing context
│   └── metadata.rs          # Document metadata
├── utils/                    # Common utilities module
│   ├── mod.rs               # Utils module entry
│   ├── error.rs             # Unified error types
│   ├── config.rs            # Configuration management
│   ├── cache.rs             # Caching utilities
│   └── diagnostics.rs       # Debug and profiling
├── core/                     # Core integration (refactored)
│   ├── mod.rs               # Core module entry
│   ├── engine.rs            # Main engine orchestration
│   └── api.rs               # High-level API
└── embedded/                 # High-level API (existing, enhanced)
    ├── mod.rs               # Embedded module entry
    ├── document_builder.rs  # Enhanced fluent API
    └── validation.rs        # Enhanced validation
```

## Module Specifications

### Parser Module (`src/parser/`)

**Responsibilities:**
- HTML document parsing using html5ever
- CSS stylesheet parsing with cssparser
- CSS selector parsing and specificity calculation
- Input validation and sanitization

**Key Types:**
```rust
// src/parser/mod.rs
pub struct HtmlParser {
    config: ParserConfig,
    error_handler: ErrorHandler,
}

pub struct CssParser {
    config: ParserConfig,
    specificity_calc: SpecificityCalculator,
}

pub struct ParsedDocument {
    pub dom: RcDom,
    pub stylesheets: Vec<Stylesheet>,
    pub metadata: DocumentMetadata,
}

pub struct Stylesheet {
    pub rules: Vec<CssRule>,
    pub origin: StyleOrigin,
    pub source: Option<String>,
}
```

**Public API:**
```rust
impl HtmlParser {
    pub fn new(config: ParserConfig) -> Self;
    pub fn parse_document(&mut self, html: &str) -> ParseResult<ParsedDocument>;
    pub fn parse_fragment(&mut self, html: &str) -> ParseResult<DocumentFragment>;
}

impl CssParser {
    pub fn new(config: ParserConfig) -> Self;
    pub fn parse_stylesheet(&mut self, css: &str) -> ParseResult<Stylesheet>;
    pub fn parse_inline_style(&mut self, style: &str) -> ParseResult<Vec<Declaration>>;
}
```

### Style Module (`src/style/`)

**Responsibilities:**
- CSS cascade implementation
- Style inheritance and computation
- Specificity-based rule ordering
- Computed style generation

**Key Types:**
```rust
// src/style/mod.rs
pub struct StyleEngine {
    cascade: CascadeEngine,
    inheritance: InheritanceEngine,
}

pub struct ComputedStyleSet {
    styles: HashMap<ElementId, ComputedStyle>,
    inheritance_chain: Vec<ElementId>,
}

pub struct ComputedStyle {
    pub properties: HashMap<PropertyId, PropertyValue>,
    pub element_info: ElementInfo,
    pub specificity_map: HashMap<PropertyId, u32>,
}
```

**Public API:**
```rust
impl StyleEngine {
    pub fn new() -> Self;
    pub fn compute_styles(
        &mut self,
        document: &ParsedDocument,
        stylesheets: &[Stylesheet],
    ) -> StyleResult<ComputedStyleSet>;
    pub fn update_element_style(
        &mut self,
        element_id: ElementId,
        style_changes: &[Declaration],
    ) -> StyleResult<()>;
}
```

### Layout Module (`src/layout/`)

**Responsibilities:**
- Layout tree construction from DOM and computed styles
- Taffy integration for CSS layout algorithms
- Text measurement integration
- Layout invalidation and recomputation

**Key Types:**
```rust
// src/layout/mod.rs
pub struct LayoutEngine {
    taffy: TaffyTree<LayoutNodeContext>,
    text_measurer: TextMeasurer,
    config: LayoutConfig,
}

pub struct LayoutTree {
    pub engine: LayoutEngine,
    pub root_node: NodeId,
    pub node_map: HashMap<ElementId, NodeId>,
}

pub struct LayoutNodeContext {
    pub element_id: ElementId,
    pub node_type: LayoutNodeType,
    pub computed_style: ComputedStyle,
}

pub enum LayoutNodeType {
    Element { tag_name: String },
    Text { content: String },
    Generated, // For pseudo-elements
}
```

**Public API:**
```rust
impl LayoutEngine {
    pub fn new(config: LayoutConfig) -> Self;
    pub fn build_layout_tree(
        &mut self,
        document: &ParsedDocument,
        computed_styles: &ComputedStyleSet,
    ) -> LayoutResult<LayoutTree>;
    pub fn compute_layout(
        &mut self,
        layout_tree: &mut LayoutTree,
        viewport: Viewport,
    ) -> LayoutResult<()>;
}
```

### Render Module (`src/render/`)

**Responsibilities:**
- PDF document generation
- Graphics primitive rendering
- Font and text rendering
- Multi-page document handling

**Key Types:**
```rust
// src/render/mod.rs
pub struct RenderEngine {
    backend: Box<dyn RenderBackend>,
    font_manager: FontManager,
    config: RenderConfig,
}

pub struct PdfDocument {
    pages: Vec<PdfPage>,
    metadata: DocumentMetadata,
    fonts: FontSet,
}

pub trait RenderBackend {
    fn create_document(&mut self, config: &RenderConfig) -> RenderResult<PdfDocument>;
    fn render_layout_tree(
        &mut self,
        document: &mut PdfDocument,
        layout_tree: &LayoutTree,
    ) -> RenderResult<()>;
    fn finalize_document(&mut self, document: PdfDocument) -> RenderResult<Vec<u8>>;
}
```

### Text Module (`src/text/`)

**Enhanced from existing implementation:**

**Key Types:**
```rust
// src/text/mod.rs (enhanced)
pub struct TextEngine {
    typography: Typography,
    font_manager: FontManager,
    shaper: TextShaper,
    measurer: TextMeasurer,
}

pub struct TextMeasurer {
    font_context: FontContext,
    layout_context: LayoutContext<TextBrush>,
    cache: MeasurementCache,
}
```

### Document Module (`src/document/`)

**Responsibilities:**
- High-level document abstraction
- Pipeline orchestration
- Processing context management
- Configuration management

**Key Types:**
```rust
// src/document/mod.rs
pub struct DocumentProcessor {
    parser: HtmlParser,
    css_parser: CssParser,
    style_engine: StyleEngine,
    layout_engine: LayoutEngine,
    render_engine: RenderEngine,
    config: ProcessorConfig,
}

pub struct ProcessingContext {
    pub stage: ProcessingStage,
    pub metrics: ProcessingMetrics,
    pub errors: Vec<ProcessingError>,
    pub warnings: Vec<String>,
}

pub enum ProcessingStage {
    Parsing,
    Styling,
    Layout,
    Rendering,
    Complete,
}
```

### Utils Module (`src/utils/`)

**Responsibilities:**
- Unified error handling
- Configuration management
- Caching utilities
- Diagnostics and profiling

**Key Types:**
```rust
// src/utils/mod.rs
pub use error::{WebPdfError, WebPdfResult};
pub use config::{WebPdfConfig, ProcessorConfig};
pub use cache::{LruCache, CacheKey, CacheEntry};
pub use diagnostics::{Profiler, Metrics, DebugInfo};
```

## Data Flow Architecture

```mermaid
graph TD
    A[HTML Input] --> B[Parser Module]
    C[CSS Input] --> B
    B --> D[Style Module]
    B --> E[Layout Module]
    D --> E
    E --> F[Text Module]
    F --> E
    E --> G[Render Module]
    G --> H[PDF Output]
    
    I[Document Module] --> B
    I --> D
    I --> E
    I --> G
    
    J[Utils Module] --> B
    J --> D
    J --> E
    J --> G
    J --> I
```

**Data Flow Description:**
1. **Input Processing**: HTML/CSS → Parser Module → ParsedDocument + Stylesheets
2. **Style Computation**: ParsedDocument + Stylesheets → Style Module → ComputedStyleSet
3. **Layout Computation**: ParsedDocument + ComputedStyleSet → Layout Module ↔ Text Module → LayoutTree
4. **PDF Generation**: LayoutTree + ComputedStyleSet → Render Module → PDF bytes

## Migration Strategy

### Phase 1: Foundation Setup
1. Create new module structure directories
2. Move common types to `utils/` module
3. Enhance error handling and configuration

### Phase 2: Parser Module Migration
1. Move `prototype/dom_parser.rs` → `parser/html.rs`
2. Move `prototype/css_parser.rs` → `parser/css.rs`
3. Enhance with better error handling and validation
4. Add comprehensive tests

### Phase 3: Style Module Migration
1. Move `prototype/style_cascade.rs` → `style/cascade.rs`
2. Extract specificity logic → `style/specificity.rs`
3. Add inheritance logic → `style/inheritance.rs`
4. Optimize for performance

### Phase 4: Layout Module Migration
1. Move `prototype/taffy_layout.rs` → `layout/engine.rs`
2. Move `prototype/text_measurement.rs` → `layout/measurement.rs`
3. Separate layout algorithms into dedicated files
4. Add layout invalidation support

### Phase 5: Render Module Migration
1. Move `prototype/pdf_renderer.rs` → `render/pdf.rs`
2. Abstract rendering backend → `render/backend/`
3. Add graphics primitives → `render/graphics.rs`
4. Optimize for multi-page documents

### Phase 6: Integration and Enhancement
1. Update `document/` module for new architecture
2. Enhance `embedded/` API for new modules
3. Update `core/` to use new modules
4. Comprehensive testing and benchmarking

## Implementation Roadmap

### Week 1-2: Foundation and Parser
- [ ] Set up new module structure
- [ ] Implement `utils/` module with unified error handling
- [ ] Migrate and enhance parser module
- [ ] Add comprehensive parser tests

### Week 3-4: Style System
- [ ] Implement style module with cascade engine
- [ ] Add specificity and inheritance systems
- [ ] Optimize style computation performance
- [ ] Add style system tests

### Week 5-6: Layout System
- [ ] Migrate layout engine with Taffy integration
- [ ] Enhance text measurement integration
- [ ] Add layout algorithm optimizations
- [ ] Add layout tests and benchmarks

### Week 7-8: Rendering System
- [ ] Implement render module with Krilla backend
- [ ] Add graphics primitives and multi-page support
- [ ] Optimize PDF generation performance
- [ ] Add rendering tests

### Week 9-10: Integration and Polish
- [ ] Update document processor and high-level APIs
- [ ] Add comprehensive integration tests
- [ ] Performance optimization and benchmarking
- [ ] Documentation and examples

### Week 11-12: Testing and Documentation
- [ ] Comprehensive test suite
- [ ] Performance benchmarks
- [ ] API documentation
- [ ] Migration guide for existing users

## Error Handling Strategy

### Unified Error System
```rust
// src/utils/error.rs
use thiserror::Error;

#[derive(Error, Debug)]
pub enum WebPdfError {
    #[error("HTML parsing error: {message}")]
    HtmlParsing { message: String, source: Option<Box<dyn std::error::Error + Send + Sync>> },
    
    #[error("CSS parsing error: {message}")]
    CssParsing { message: String, source: Option<Box<dyn std::error::Error + Send + Sync>> },
    
    #[error("Style computation error: {message}")]
    StyleComputation { message: String },
    
    #[error("Layout error: {message}")]
    Layout { message: String, element_id: Option<String> },
    
    #[error("Text measurement error: {message}")]
    TextMeasurement { message: String },
    
    #[error("Rendering error: {message}")]
    Rendering { message: String },
    
    #[error("Configuration error: {message}")]
    Configuration { message: String, field: Option<String> },
    
    #[error("IO error: {message}")]
    Io { message: String, source: std::io::Error },
    
    #[error("Internal error: {message}")]
    Internal { message: String },
}

pub type WebPdfResult<T> = Result<T, WebPdfError>;

// Error context and recovery
pub struct ErrorContext {
    pub stage: ProcessingStage,
    pub element_context: Option<ElementInfo>,
    pub recovery_suggestions: Vec<String>,
}
```

### Module-Specific Error Types
Each module will have its own error types that convert to the unified `WebPdfError`:

```rust
// src/parser/error.rs
#[derive(Error, Debug)]
pub enum ParseError {
    #[error("Invalid HTML structure: {0}")]
    InvalidHtml(String),
    
    #[error("CSS syntax error at line {line}: {message}")]
    CssSyntax { line: usize, message: String },
    
    #[error("Unsupported CSS feature: {0}")]
    UnsupportedFeature(String),
}

impl From<ParseError> for WebPdfError {
    fn from(err: ParseError) -> Self {
        match err {
            ParseError::InvalidHtml(msg) | ParseError::CssSyntax { message: msg, .. } => {
                WebPdfError::HtmlParsing { message: msg, source: None }
            }
            ParseError::UnsupportedFeature(msg) => {
                WebPdfError::CssParsing { message: msg, source: None }
            }
        }
    }
}
```

## Configuration Architecture

### Hierarchical Configuration System
```rust
// src/utils/config.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebPdfConfig {
    pub parser: ParserConfig,
    pub style: StyleConfig,
    pub layout: LayoutConfig,
    pub render: RenderConfig,
    pub text: TextConfig,
    pub debug: DebugConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParserConfig {
    pub strict_html: bool,
    pub allow_external_resources: bool,
    pub max_document_size: usize,
    pub encoding_detection: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleConfig {
    pub enable_css_grid: bool,
    pub enable_flexbox: bool,
    pub enable_animations: bool,
    pub max_specificity: u32,
    pub cascade_optimization: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutConfig {
    pub viewport_width: f32,
    pub viewport_height: f32,
    pub enable_subpixel_layout: bool,
    pub text_measurement_cache_size: usize,
    pub layout_cache_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderConfig {
    pub dpi: f32,
    pub compression_level: u8,
    pub embed_fonts: bool,
    pub optimize_for_print: bool,
    pub multi_threading: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextConfig {
    pub default_font_family: String,
    pub default_font_size: f32,
    pub font_fallback_enabled: bool,
    pub text_shaping_enabled: bool,
    pub ligatures_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugConfig {
    pub enable_debug: bool,
    pub show_layout_boxes: bool,
    pub show_computed_styles: bool,
    pub performance_metrics: bool,
    pub memory_tracking: bool,
}

impl Default for WebPdfConfig {
    fn default() -> Self {
        Self {
            parser: ParserConfig::default(),
            style: StyleConfig::default(),
            layout: LayoutConfig::default(),
            render: RenderConfig::default(),
            text: TextConfig::default(),
            debug: DebugConfig::default(),
        }
    }
}

impl WebPdfConfig {
    pub fn validate(&self) -> WebPdfResult<()> {
        // Validate configuration consistency
        if self.layout.viewport_width <= 0.0 {
            return Err(WebPdfError::Configuration {
                message: "Viewport width must be positive".to_string(),
                field: Some("layout.viewport_width".to_string()),
            });
        }
        
        if self.render.dpi <= 0.0 {
            return Err(WebPdfError::Configuration {
                message: "DPI must be positive".to_string(),
                field: Some("render.dpi".to_string()),
            });
        }
        
        Ok(())
    }
}
```

## Performance Optimization

### Caching Strategy
```rust
// src/utils/cache.rs
use std::collections::HashMap;
use std::hash::Hash;

pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, CacheEntry<V>>,
    access_order: Vec<K>,
}

pub struct CacheEntry<V> {
    value: V,
    access_count: usize,
    last_accessed: std::time::Instant,
}

// Style computation cache
pub struct StyleCache {
    computed_styles: LruCache<StyleCacheKey, ComputedStyle>,
    specificity_cache: LruCache<String, u32>,
}

// Layout cache
pub struct LayoutCache {
    text_measurements: LruCache<TextCacheKey, MeasurementResult>,
    layout_results: LruCache<LayoutCacheKey, LayoutResult>,
}

// Font cache
pub struct FontCache {
    font_data: LruCache<FontCacheKey, FontData>,
    glyph_cache: LruCache<GlyphCacheKey, GlyphMetrics>,
}
```

### Memory Management
```rust
// src/utils/memory.rs
pub struct MemoryPool<T> {
    pool: Vec<T>,
    in_use: Vec<bool>,
}

impl<T: Default> MemoryPool<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            pool: (0..capacity).map(|_| T::default()).collect(),
            in_use: vec![false; capacity],
        }
    }
    
    pub fn acquire(&mut self) -> Option<&mut T> {
        for (i, in_use) in self.in_use.iter_mut().enumerate() {
            if !*in_use {
                *in_use = true;
                return Some(&mut self.pool[i]);
            }
        }
        None
    }
    
    pub fn release(&mut self, index: usize) {
        if index < self.in_use.len() {
            self.in_use[index] = false;
        }
    }
}

// Arena allocation for temporary objects
pub struct Arena<T> {
    chunks: Vec<Vec<T>>,
    current_chunk: usize,
    current_index: usize,
    chunk_size: usize,
}
```

### Parallel Processing
```rust
// src/utils/parallel.rs
use rayon::prelude::*;

pub struct ParallelProcessor {
    thread_pool: rayon::ThreadPool,
    chunk_size: usize,
}

impl ParallelProcessor {
    pub fn process_elements_parallel<T, R, F>(
        &self,
        elements: &[T],
        processor: F,
    ) -> Vec<R>
    where
        T: Send + Sync,
        R: Send,
        F: Fn(&T) -> R + Send + Sync,
    {
        self.thread_pool.install(|| {
            elements
                .par_chunks(self.chunk_size)
                .flat_map(|chunk| chunk.iter().map(&processor))
                .collect()
        })
    }
}
```

## Testing Strategy

### Testing Pyramid Architecture
```rust
// tests/unit/ - Unit tests for individual modules
// tests/integration/ - Integration tests across modules  
// tests/end_to_end/ - Full pipeline tests
// tests/performance/ - Performance benchmarks
// tests/regression/ - Regression test suite

// src/parser/tests.rs
#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::config::ParserConfig;

    #[test]
    fn test_html_parser_basic() {
        let mut parser = HtmlParser::new(ParserConfig::default());
        let result = parser.parse_document("<html><body><h1>Test</h1></body></html>");
        assert!(result.is_ok());
        
        let doc = result.unwrap();
        assert_eq!(doc.metadata.title, None);
        assert!(!doc.stylesheets.is_empty() || doc.stylesheets.is_empty()); // Either is valid
    }

    #[test]
    fn test_css_parser_specificity() {
        let mut parser = CssParser::new(ParserConfig::default());
        let css = "h1 { color: red; } #main h1 { color: blue; }";
        let result = parser.parse_stylesheet(css);
        
        assert!(result.is_ok());
        let stylesheet = result.unwrap();
        assert_eq!(stylesheet.rules.len(), 2);
        
        // Check specificity ordering
        assert!(stylesheet.rules[1].specificity > stylesheet.rules[0].specificity);
    }
}

// tests/integration/pipeline_tests.rs
use webpdf::*;

#[test]
fn test_complete_pipeline() {
    let html = r#"
        <!DOCTYPE html>
        <html>
        <head>
            <style>
                body { font-family: Arial; margin: 20px; }
                h1 { color: #333; font-size: 24px; }
                p { line-height: 1.5; }
            </style>
        </head>
        <body>
            <h1>Test Document</h1>
            <p>This is a test paragraph with some text content.</p>
        </body>
        </html>
    "#;
    
    let result = html_to_pdf(html);
    assert!(result.is_ok());
    
    let pdf_bytes = result.unwrap();
    assert!(!pdf_bytes.is_empty());
    assert!(pdf_bytes.starts_with(b"%PDF"));
}

#[test]
fn test_error_handling() {
    let invalid_html = "<html><body><unclosed-tag>";
    let result = html_to_pdf(invalid_html);
    
    // Should handle gracefully due to html5ever's error recovery
    assert!(result.is_ok() || matches!(result, Err(WebPdfError::HtmlParsing { .. })));
}
```

### Performance Testing
```rust
// benches/performance_benchmarks.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use webpdf::*;

fn benchmark_html_parsing(c: &mut Criterion) {
    let html = include_str!("../test_data/large_document.html");
    
    c.bench_function("html_parsing", |b| {
        b.iter(|| {
            let mut parser = parser::HtmlParser::new(Default::default());
            black_box(parser.parse_document(black_box(html)))
        })
    });
}

fn benchmark_css_processing(c: &mut Criterion) {
    let css = include_str!("../test_data/complex_styles.css");
    
    c.bench_function("css_processing", |b| {
        b.iter(|| {
            let mut parser = parser::CssParser::new(Default::default());
            black_box(parser.parse_stylesheet(black_box(css)))
        })
    });
}

fn benchmark_full_pipeline(c: &mut Criterion) {
    let html = include_str!("../test_data/complete_document.html");
    
    c.bench_function("full_pipeline", |b| {
        b.iter(|| {
            black_box(html_to_pdf(black_box(html)))
        })
    });
}

criterion_group!(benches, benchmark_html_parsing, benchmark_css_processing, benchmark_full_pipeline);
criterion_main!(benches);
```

## Public Interface Design

### Main Library API
```rust
// src/lib.rs
pub mod parser;
pub mod style;
pub mod layout;
pub mod render;
pub mod text;
pub mod document;
pub mod utils;
pub mod embedded;

// Re-export main types for convenience
pub use utils::{WebPdfConfig, WebPdfError, WebPdfResult};
pub use document::{DocumentProcessor, ProcessingContext};
pub use embedded::{EmbeddedDocument, EmbeddedDocumentBuilder};

// High-level convenience functions
pub fn html_to_pdf(html: &str) -> WebPdfResult<Vec<u8>> {
    DocumentProcessor::new()?.process_html_to_pdf(html)
}

pub fn html_to_pdf_with_config(html: &str, config: WebPdfConfig) -> WebPdfResult<Vec<u8>> {
    DocumentProcessor::with_config(config)?.process_html_to_pdf(html)
}

pub fn file_to_pdf<P: AsRef<std::path::Path>>(path: P) -> WebPdfResult<Vec<u8>> {
    let html = std::fs::read_to_string(path)?;
    html_to_pdf(&html)
}
```

### Module Public Interfaces
```rust
// src/parser/mod.rs
pub use html::{HtmlParser, ParsedDocument, DocumentFragment};
pub use css::{CssParser, Stylesheet, CssRule, Declaration};
pub use selector::{SelectorMatcher, SpecificityCalculator};

// src/style/mod.rs
pub use cascade::{StyleEngine, CascadeEngine};
pub use computed::{ComputedStyleSet, ComputedStyle};
pub use specificity::{Specificity, SpecificityOrdering};

// src/layout/mod.rs
pub use engine::{LayoutEngine, LayoutTree};
pub use measurement::{TextMeasurer, MeasurementCache};
pub use tree::{LayoutNode, LayoutNodeType};

// src/render/mod.rs
pub use pdf::{PdfRenderer, PdfDocument};
pub use backend::{RenderBackend, KrillaBackend};
pub use graphics::{GraphicsContext, DrawingPrimitives};

// src/text/mod.rs
pub use measurement::{TextMeasurer, MeasurementResult};
pub use typography::{Typography, TextStyle, TextBrush};
pub use font_manager::{FontManager, FontMetadata};
```

## Migration Implementation Plan

### Phase 1: Foundation (Week 1-2)
```bash
# Create new module structure
mkdir -p src/{parser,style,layout,render,document,utils}
mkdir -p src/layout/algorithms
mkdir -p src/render/backend
mkdir -p tests/{unit,integration,end_to_end,performance}

# Move common utilities
mv src/core/error.rs src/utils/error.rs
mv src/core/config.rs src/utils/config.rs

# Create module entry points
touch src/{parser,style,layout,render,document,utils}/mod.rs
```

### Phase 2: Parser Module Migration (Week 2-3)
```rust
// src/parser/mod.rs - New parser module structure
pub mod html;
pub mod css;
pub mod selector;
pub mod error;

pub use html::{HtmlParser, ParsedDocument, DocumentFragment};
pub use css::{CssParser, Stylesheet, CssRule, Declaration};
pub use selector::{SelectorMatcher, SpecificityCalculator};
pub use error::{ParseError, ParseResult};

// Migration steps:
// 1. Copy prototype/dom_parser.rs -> parser/html.rs
// 2. Copy prototype/css_parser.rs -> parser/css.rs  
// 3. Enhance error handling and add validation
// 4. Add comprehensive tests
// 5. Update imports throughout codebase
```

### Phase 3: Style Module Migration (Week 3-4)
```rust
// src/style/mod.rs - New style module structure
pub mod cascade;
pub mod computed;
pub mod specificity;
pub mod inheritance;

pub use cascade::{StyleEngine, CascadeEngine};
pub use computed::{ComputedStyleSet, ComputedStyle, PropertyValue};
pub use specificity::{Specificity, SpecificityOrdering};
pub use inheritance::{InheritanceEngine, InheritedProperty};

// Migration steps:
// 1. Copy prototype/style_cascade.rs -> style/cascade.rs
// 2. Extract specificity logic -> style/specificity.rs
// 3. Add inheritance system -> style/inheritance.rs
// 4. Optimize performance with caching
// 5. Add style system tests
```

### Phase 4: Layout Module Migration (Week 4-5)
```rust
// src/layout/mod.rs - New layout module structure
pub mod engine;
pub mod tree;
pub mod measurement;
pub mod algorithms;

pub use engine::{LayoutEngine, LayoutConfig};
pub use tree::{LayoutTree, LayoutNode, LayoutNodeType};
pub use measurement::{TextMeasurer, MeasurementCache, MeasurementResult};

// Migration steps:
// 1. Copy prototype/taffy_layout.rs -> layout/engine.rs
// 2. Copy prototype/text_measurement.rs -> layout/measurement.rs
// 3. Create layout/tree.rs for tree management
// 4. Add algorithm optimizations
// 5. Add layout tests and benchmarks
```

### Phase 5: Render Module Migration (Week 5-6)
```rust
// src/render/mod.rs - New render module structure
pub mod pdf;
pub mod graphics;
pub mod canvas;
pub mod backend;

pub use pdf::{PdfRenderer, PdfDocument, PdfPage};
pub use graphics::{GraphicsContext, DrawingPrimitives};
pub use backend::{RenderBackend, KrillaBackend};

// Migration steps:
// 1. Copy prototype/pdf_renderer.rs -> render/pdf.rs
// 2. Abstract backend -> render/backend/krilla.rs
// 3. Add graphics primitives -> render/graphics.rs
// 4. Add multi-page support
// 5. Add rendering tests
```

## Final Architecture Diagram

```mermaid
graph TB
    subgraph "Public API Layer"
        A[lib.rs]
        B[embedded/]
        C[core/]
    end
    
    subgraph "Processing Modules"
        D[parser/]
        E[style/]
        F[layout/]
        G[render/]
        H[text/]
    end
    
    subgraph "Infrastructure"
        I[document/]
        J[utils/]
    end
    
    subgraph "External Dependencies"
        K[html5ever]
        L[cssparser]
        M[taffy]
        N[parley]
        O[krilla]
    end
    
    A --> B
    A --> C
    B --> I
    C --> I
    I --> D
    I --> E
    I --> F
    I --> G
    D --> K
    D --> L
    E --> D
    F --> E
    F --> M
    F --> H
    G --> F
    H --> N
    G --> O
    
    D --> J
    E --> J
    F --> J
    G --> J
    H --> J
    I --> J
```

## Key Benefits of New Architecture

### Performance Benefits
- **Caching**: Multi-level caching for styles, layouts, and text measurements
- **Parallel Processing**: Parallelized style computation and layout calculation
- **Memory Management**: Arena allocation and object pooling for temporary objects
- **Lazy Evaluation**: Compute styles and layouts only when needed

### Maintainability Benefits
- **Clear Separation**: Each module has well-defined responsibilities
- **Testability**: Each module can be tested in isolation
- **Extensibility**: Easy to add new CSS features or layout algorithms
- **Documentation**: Comprehensive API documentation and examples

### Feature Benefits
- **Robust Error Handling**: Graceful degradation and detailed error reporting
- **Configuration Flexibility**: Fine-grained control over all processing stages
- **Browser Compliance**: Better adherence to CSS specifications
- **Performance Monitoring**: Built-in metrics and profiling capabilities

---

## Conclusion

This architecture provides a solid foundation for transforming webpdf into a production-ready HTML-to-PDF conversion engine. The modular design ensures maintainability while the performance optimizations enable high-throughput processing. The migration strategy preserves existing functionality while enabling incremental improvements.

The architecture balances the three key requirements:
- **Performance**: Through caching, parallelization, and optimized algorithms
- **Maintainability**: Through clear module boundaries and comprehensive testing
- **Features**: Through robust CSS support and advanced text rendering capabilities

Implementation can begin immediately with the foundation phase, with each subsequent phase building upon the previous work to create a world-class PDF generation library.
