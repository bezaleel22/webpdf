//! # Layout Module
//! 
//! This module provides comprehensive layout computation for the WebPDF browser engine.
//! It integrates CSS layout algorithms through Taffy and provides text measurement
//! capabilities through Parley integration.
//!
//! ## Features
//! 
//! - **CSS Layout Engine**: Complete implementation of CSS layout algorithms including
//!   flexbox, grid, and block layout through Taffy integration
//! - **Text Layout**: Advanced text measurement and layout with font support
//! - **Box Model**: Full CSS box model implementation with margin, border, padding
//! - **Performance Optimization**: Caching and efficient layout computation
//! - **Error Handling**: Comprehensive error handling with WebPDF error system
//!
//! ## Architecture
//!
//! The layout module is organized into several key components:
//!
//! - [`LayoutEngine`]: Main layout computation engine
//! - [`TextMeasurer`]: Text measurement and layout functionality  
//! - [`BoxModelCalculator`]: CSS box model calculations
//! - [`LayoutTree`]: Layout tree representation and management
//!
//! ## Example Usage
//!
//! ```rust
//! use webpdf::layout::{LayoutEngine, LayoutTree, Viewport};
//! use webpdf::utils::config::LayoutConfig;
//! use webpdf::parser::ParsedDocument;
//! use webpdf::style::ComputedStyleSet;
//!
//! // Create layout engine
//! let config = LayoutConfig::default();
//! let mut engine = LayoutEngine::new(config);
//!
//! // Build layout tree from document and styles
//! let layout_tree = engine.build_layout_tree(&document, &computed_styles)?;
//!
//! // Compute layout for viewport
//! let viewport = Viewport::new(800.0, 600.0);
//! engine.compute_layout(&mut layout_tree, viewport)?;
//! ```

use crate::parser::ParsedDocument;
use crate::style::{ComputedStyleSet, ComputedStyle, ElementId};
use crate::utils::{WebPdfError, WebPdfResult, cache::LruCache, config::LayoutConfig};
use std::collections::HashMap;
use taffy::prelude::*;

// Re-export submodules
pub mod engine;
pub mod text;
pub mod box_model;

// Re-export main types
pub use engine::{LayoutEngine, LayoutNodeContext, LayoutNodeType, PseudoElementType};
pub use text::{TextMeasurer, FontMetrics, TextBrush, TextLayout};
pub use box_model::{BoxModelCalculator, BoxModel, BoxEdges, BoxConstraints, BoxSizing};

/// Viewport dimensions for layout computation
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    /// Viewport width in pixels
    pub width: f32,
    /// Viewport height in pixels  
    pub height: f32,
}

impl Viewport {
    /// Create a new viewport with specified dimensions
    pub fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }

    /// Get viewport area in square pixels
    pub fn area(&self) -> f32 {
        self.width * self.height
    }

    /// Get viewport aspect ratio (width/height)
    pub fn aspect_ratio(&self) -> f32 {
        if self.height > 0.0 {
            self.width / self.height
        } else {
            1.0
        }
    }
}

impl Default for Viewport {
    fn default() -> Self {
        Self::new(800.0, 600.0)
    }
}

/// Layout computation context
#[derive(Debug, Clone)]
pub struct LayoutContext {
    /// Current viewport for layout
    pub viewport: Viewport,
    /// Layout configuration
    pub config: LayoutConfig,
    /// Current DPI scaling factor
    pub dpi_scale: f32,
    /// Layout generation ID for cache invalidation
    pub generation: u32,
}

impl LayoutContext {
    /// Create new layout context
    pub fn new(viewport: Viewport, config: LayoutConfig) -> Self {
        Self {
            viewport,
            config,
            dpi_scale: 1.0,
            generation: 0,
        }
    }

    /// Update viewport and increment generation
    pub fn update_viewport(&mut self, viewport: Viewport) {
        self.viewport = viewport;
        self.generation += 1;
    }

    /// Update DPI scale and increment generation
    pub fn update_dpi_scale(&mut self, dpi_scale: f32) {
        self.dpi_scale = dpi_scale;
        self.generation += 1;
    }
}

/// Layout tree representation
pub struct LayoutTree {
    /// Taffy layout engine instance
    pub engine: TaffyTree<LayoutNodeContext>,
    /// Root node of the layout tree
    pub root_node: NodeId,
    /// Mapping from element IDs to layout nodes
    pub node_map: HashMap<ElementId, NodeId>,
    /// Layout result cache
    pub cache: LruCache<String, LayoutResult>,
    /// Layout configuration
    pub config: LayoutConfig,
    /// Performance metrics
    pub metrics: LayoutMetrics,
}

impl LayoutTree {
    /// Create a new empty layout tree
    pub fn new(config: LayoutConfig) -> Self {
        let cache_size = if config.layout_cache_enabled { 1000 } else { 0 };
        
        Self {
            engine: TaffyTree::new(),
            root_node: NodeId::new(0), // Will be set properly during tree construction
            node_map: HashMap::new(),
            cache: LruCache::new(cache_size),
            config,
            metrics: LayoutMetrics::default(),
        }
    }

    /// Get layout result for an element
    pub fn get_layout(&self, element_id: ElementId) -> Option<&Layout> {
        if let Some(&node_id) = self.node_map.get(&element_id) {
            self.engine.layout(node_id).ok()
        } else {
            None
        }
    }

    /// Get cached layout result
    pub fn get_cached_layout(&mut self, element_id: ElementId) -> Option<LayoutResult> {
        let cache_key = format!("layout_{}", element_id);
        self.cache.get(&cache_key)
    }

    /// Clear layout cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
        self.metrics.cache_clears += 1;
    }

    /// Get layout tree statistics
    pub fn stats(&self) -> LayoutTreeStats {
        LayoutTreeStats {
            total_nodes: self.node_map.len(),
            cache_entries: self.cache.len(),
            cache_memory_usage: self.cache.stats().memory_usage,
            cache_hit_rate: self.cache.hit_ratio() as f32,
            metrics: self.metrics.clone(),
        }
    }
}

/// Complete layout result for an element
#[derive(Clone)]
pub struct LayoutResult {
    /// Taffy layout result
    pub layout: Layout,
    /// Element ID this layout belongs to
    pub element_id: ElementId,
    /// Computed box model
    pub box_model: BoxModel,
    /// Text layout if applicable
    pub text_layout: Option<TextLayout>,
}

impl std::fmt::Debug for LayoutResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LayoutResult")
            .field("layout", &self.layout)
            .field("element_id", &self.element_id)
            .field("box_model", &self.box_model)
            .field("has_text_layout", &self.text_layout.is_some())
            .finish()
    }
}

impl LayoutResult {
    /// Get final positioned bounds including box model
    pub fn positioned_bounds(&self) -> taffy::geometry::Rect<f32> {
        taffy::geometry::Rect {
            left: self.layout.location.x - self.box_model.margin.left,
            top: self.layout.location.y - self.box_model.margin.top,
            right: self.layout.location.x + self.layout.size.width + self.box_model.margin.right,
            bottom: self.layout.location.y + self.layout.size.height + self.box_model.margin.bottom,
        }
    }

    /// Get content bounds (inside padding)
    pub fn content_bounds(&self) -> taffy::geometry::Rect<f32> {
        let padding_left = self.box_model.padding.left;
        let padding_top = self.box_model.padding.top;
        let content_width = self.layout.size.width - self.box_model.padding.left - self.box_model.padding.right;
        let content_height = self.layout.size.height - self.box_model.padding.top - self.box_model.padding.bottom;
        
        taffy::geometry::Rect {
            left: self.layout.location.x + padding_left,
            top: self.layout.location.y + padding_top,
            right: self.layout.location.x + padding_left + content_width,
            bottom: self.layout.location.y + padding_top + content_height,
        }
    }

    /// Check if point is inside element bounds
    pub fn contains_point(&self, x: f32, y: f32) -> bool {
        let bounds = self.positioned_bounds();
        x >= bounds.left && x <= bounds.right && y >= bounds.top && y <= bounds.bottom
    }
}

/// Layout tree statistics
#[derive(Debug, Clone)]
pub struct LayoutTreeStats {
    /// Total number of layout nodes
    pub total_nodes: usize,
    /// Number of cached layout results
    pub cache_entries: usize,
    /// Cache memory usage in bytes
    pub cache_memory_usage: usize,
    /// Cache hit rate (0.0 to 1.0)
    pub cache_hit_rate: f32,
    /// Performance metrics
    pub metrics: LayoutMetrics,
}

/// Performance metrics for layout operations
#[derive(Debug, Clone, Default)]
pub struct LayoutMetrics {
    /// Total layout computation time in milliseconds
    pub computation_time_ms: u64,
    /// Time spent on text measurement in milliseconds
    pub text_measurement_time_ms: u64,
    /// Time spent on box model calculations in milliseconds
    pub box_model_time_ms: u64,
    /// Number of layout computations performed
    pub computations_performed: usize,
    /// Number of cache hits
    pub cache_hits: usize,
    /// Number of cache misses
    pub cache_misses: usize,
    /// Number of cache clears
    pub cache_clears: usize,
    /// Memory usage in bytes
    pub memory_usage: usize,
}

impl LayoutMetrics {
    /// Get cache hit ratio
    pub fn cache_hit_ratio(&self) -> f32 {
        let total_accesses = self.cache_hits + self.cache_misses;
        if total_accesses > 0 {
            self.cache_hits as f32 / total_accesses as f32
        } else {
            0.0
        }
    }

    /// Get average computation time per operation
    pub fn avg_computation_time_ms(&self) -> f32 {
        if self.computations_performed > 0 {
            self.computation_time_ms as f32 / self.computations_performed as f32
        } else {
            0.0
        }
    }

    /// Reset all metrics to zero
    pub fn reset(&mut self) {
        *self = Default::default();
    }
}

/// Layout direction for text and element flow
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutDirection {
    /// Left-to-right layout (default for most languages)
    LeftToRight,
    /// Right-to-left layout (Arabic, Hebrew, etc.)
    RightToLeft,
}

impl Default for LayoutDirection {
    fn default() -> Self {
        Self::LeftToRight
    }
}

/// Writing mode for text layout
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WritingMode {
    /// Horizontal text, top to bottom
    HorizontalTb,
    /// Vertical text, right to left
    VerticalRl,
    /// Vertical text, left to right
    VerticalLr,
}

impl Default for WritingMode {
    fn default() -> Self {
        Self::HorizontalTb
    }
}

/// Layout invalidation reasons
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidationReason {
    /// Viewport size changed
    ViewportChange,
    /// Style properties changed
    StyleChange,
    /// DOM structure changed
    DomChange,
    /// Font loading completed
    FontLoad,
    /// User initiated refresh
    UserRefresh,
}

/// Layout hint for optimization
#[derive(Debug, Clone)]
pub struct LayoutHint {
    /// Suggested viewport for layout
    pub suggested_viewport: Option<Viewport>,
    /// Elements that likely need relayout
    pub dirty_elements: Vec<ElementId>,
    /// Invalidation reason
    pub reason: InvalidationReason,
    /// Priority level (higher = more urgent)
    pub priority: u8,
}

impl LayoutHint {
    /// Create a new layout hint
    pub fn new(reason: InvalidationReason) -> Self {
        Self {
            suggested_viewport: None,
            dirty_elements: Vec::new(),
            reason,
            priority: 1,
        }
    }

    /// Add an element that needs relayout
    pub fn add_dirty_element(&mut self, element_id: ElementId) {
        if !self.dirty_elements.contains(&element_id) {
            self.dirty_elements.push(element_id);
        }
    }

    /// Set suggested viewport
    pub fn with_viewport(mut self, viewport: Viewport) -> Self {
        self.suggested_viewport = Some(viewport);
        self
    }

    /// Set priority level
    pub fn with_priority(mut self, priority: u8) -> Self {
        self.priority = priority;
        self
    }
}

/// Main layout interface for computing element layouts
pub trait LayoutComputation {
    /// Compute layout for a document
    fn compute_layout(
        &mut self,
        document: &ParsedDocument,
        computed_styles: &ComputedStyleSet,
        viewport: Viewport,
    ) -> WebPdfResult<LayoutTree>;

    /// Recompute layout with hints for optimization
    fn recompute_layout(
        &mut self,
        layout_tree: &mut LayoutTree,
        hint: LayoutHint,
    ) -> WebPdfResult<()>;

    /// Get layout metrics
    fn metrics(&self) -> &LayoutMetrics;
}

/// Layout computation implementation using LayoutEngine
impl LayoutComputation for LayoutEngine {
    fn compute_layout(
        &mut self,
        document: &ParsedDocument,
        computed_styles: &ComputedStyleSet,
        viewport: Viewport,
    ) -> WebPdfResult<LayoutTree> {
        // Build layout tree
        let mut layout_tree = self.build_layout_tree(document, computed_styles)?;
        
        // Compute layout
        self.compute_layout(&mut layout_tree, viewport)?;
        
        Ok(layout_tree)
    }

    fn recompute_layout(
        &mut self,
        layout_tree: &mut LayoutTree,
        hint: LayoutHint,
    ) -> WebPdfResult<()> {
        // Use hint to optimize recomputation
        match hint.reason {
            InvalidationReason::ViewportChange => {
                if let Some(viewport) = hint.suggested_viewport {
                    self.compute_layout(layout_tree, viewport)?;
                }
            }
            InvalidationReason::StyleChange | InvalidationReason::DomChange => {
                // Clear cache for dirty elements
                for element_id in &hint.dirty_elements {
                    let cache_key = format!("layout_{}", element_id);
                    layout_tree.cache.remove(&cache_key);
                }
                
                // Recompute with current viewport
                let viewport = Viewport::new(
                    layout_tree.config.viewport_width,
                    layout_tree.config.viewport_height,
                );
                self.compute_layout(layout_tree, viewport)?;
            }
            _ => {
                // Full recomputation
                layout_tree.clear_cache();
                let viewport = Viewport::new(
                    layout_tree.config.viewport_width,
                    layout_tree.config.viewport_height,
                );
                self.compute_layout(layout_tree, viewport)?;
            }
        }
        
        Ok(())
    }

    fn metrics(&self) -> &LayoutMetrics {
        self.metrics()
    }
}

/// Utility functions for layout operations

/// Create a basic layout hint for viewport changes
pub fn viewport_change_hint(viewport: Viewport) -> LayoutHint {
    LayoutHint::new(InvalidationReason::ViewportChange)
        .with_viewport(viewport)
        .with_priority(3)
}

/// Create a layout hint for style changes
pub fn style_change_hint(dirty_elements: Vec<ElementId>) -> LayoutHint {
    let mut hint = LayoutHint::new(InvalidationReason::StyleChange)
        .with_priority(2);
    
    for element_id in dirty_elements {
        hint.add_dirty_element(element_id);
    }
    
    hint
}

/// Create a layout hint for DOM structure changes
pub fn dom_change_hint(dirty_elements: Vec<ElementId>) -> LayoutHint {
    let mut hint = LayoutHint::new(InvalidationReason::DomChange)
        .with_priority(5); // High priority for structural changes
    
    for element_id in dirty_elements {
        hint.add_dirty_element(element_id);
    }
    
    hint
}

/// Convert Taffy size to WebPDF size
pub fn taffy_size_to_size(taffy_size: taffy::geometry::Size<f32>) -> Size<f32> {
    Size {
        width: taffy_size.width,
        height: taffy_size.height,
    }
}

/// Convert WebPDF size to Taffy size  
pub fn size_to_taffy_size(size: Size<f32>) -> taffy::geometry::Size<f32> {
    taffy::geometry::Size {
        width: size.width,
        height: size.height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::config::LayoutConfig;

    #[test]
    fn test_viewport_creation() {
        let viewport = Viewport::new(800.0, 600.0);
        assert_eq!(viewport.width, 800.0);
        assert_eq!(viewport.height, 600.0);
        assert_eq!(viewport.area(), 480000.0);
        assert!((viewport.aspect_ratio() - 1.333).abs() < 0.01);
    }

    #[test]
    fn test_layout_context() {
        let viewport = Viewport::new(1024.0, 768.0);
        let config = LayoutConfig::default();
        let mut context = LayoutContext::new(viewport, config);
        
        assert_eq!(context.generation, 0);
        assert_eq!(context.dpi_scale, 1.0);
        
        context.update_viewport(Viewport::new(800.0, 600.0));
        assert_eq!(context.generation, 1);
        
        context.update_dpi_scale(2.0);
        assert_eq!(context.generation, 2);
    }

    #[test]
    fn test_layout_tree_creation() {
        let config = LayoutConfig::default();
        let layout_tree = LayoutTree::new(config);
        
        assert_eq!(layout_tree.node_map.len(), 0);
        assert_eq!(layout_tree.cache.len(), 0);
    }

    #[test]
    fn test_layout_metrics() {
        let mut metrics = LayoutMetrics::default();
        
        metrics.cache_hits = 10;
        metrics.cache_misses = 5;
        metrics.computation_time_ms = 100;
        metrics.computations_performed = 10;
        
        assert!((metrics.cache_hit_ratio() - 0.666).abs() < 0.01);
        assert_eq!(metrics.avg_computation_time_ms(), 10.0);
        
        metrics.reset();
        assert_eq!(metrics.cache_hits, 0);
        assert_eq!(metrics.computation_time_ms, 0);
    }

    #[test]
    fn test_layout_hint() {
        let mut hint = LayoutHint::new(InvalidationReason::StyleChange);
        
        hint.add_dirty_element(1);
        hint.add_dirty_element(2);
        hint.add_dirty_element(1); // Duplicate, should not be added
        
        assert_eq!(hint.dirty_elements.len(), 2);
        assert_eq!(hint.reason, InvalidationReason::StyleChange);
        
        let hint_with_viewport = hint.with_viewport(Viewport::new(1200.0, 800.0));
        assert!(hint_with_viewport.suggested_viewport.is_some());
    }

    #[test]
    fn test_utility_functions() {
        let viewport = Viewport::new(1024.0, 768.0);
        let hint = viewport_change_hint(viewport);
        
        assert_eq!(hint.reason, InvalidationReason::ViewportChange);
        assert_eq!(hint.priority, 3);
        assert!(hint.suggested_viewport.is_some());
        
        let style_hint = style_change_hint(vec![1, 2, 3]);
        assert_eq!(style_hint.dirty_elements.len(), 3);
        assert_eq!(style_hint.reason, InvalidationReason::StyleChange);
    }
}