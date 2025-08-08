//! # Style Module - Phase 3 Implementation
//! 
//! This module provides unified style computation capabilities for the WebPDF browser engine.
//! It implements CSS cascade, computed style generation, and style tree construction according
//! to the CSS specification and WebPDF architecture.
//! 
//! ## Architecture
//! 
//! The style module follows a modular design:
//! - [`StyleEngine`] - Main style computation engine with cascade and inheritance
//! - [`CascadeEngine`] - CSS cascade implementation with specificity resolution
//! - [`ComputedStyleSystem`] - Computed style generation and value resolution
//! - [`StyleTree`] - Styled DOM tree construction and management
//! 
//! ## Usage
//! 
//! ```rust
//! use webpdf::style::{StyleEngine, StyleConfig};
//! use webpdf::parser::ParsedDocument;
//! 
//! let config = StyleConfig::default();
//! let mut style_engine = StyleEngine::new(config);
//! 
//! let computed_styles = style_engine.compute_styles(&document, &stylesheets)?;
//! let style_tree = style_engine.build_style_tree(&document, &computed_styles)?;
//! ```

pub mod cascade;
pub mod computed;
pub mod tree;

use crate::parser::{ParsedDocument, Stylesheet, CssRule, Declaration};
use crate::utils::{WebPdfError, WebPdfResult, config::StyleConfig, cache::LruCache};
use std::collections::HashMap;
use markup5ever_rcdom::Handle;

// Re-export key types
pub use cascade::{CascadeEngine, CascadeContext, SpecificityCalculator};
pub use computed::{ComputedStyleSystem, ComputedStyle, ComputedStyleSet, PropertyValue};
pub use tree::{StyleTree, StyledNode, StyleTreeBuilder};

/// Unique identifier for DOM elements during style computation
pub type ElementId = usize;

/// Main style computation engine
///
/// The `StyleEngine` coordinates all style-related operations including CSS cascade,
/// computed style generation, and style tree construction. It integrates with the
/// parser module and provides optimized style computation with caching.
pub struct StyleEngine {
    /// CSS cascade engine for rule ordering and specificity
    cascade: CascadeEngine,
    /// Computed style system for value resolution
    computed: ComputedStyleSystem,
    /// Style tree builder for DOM integration
    tree_builder: StyleTreeBuilder,
    /// Engine configuration
    config: StyleConfig,
    /// Style computation cache
    cache: LruCache<String, ComputedStyleSet>,
    /// Performance metrics
    metrics: StyleMetrics,
}

// Manual Debug implementation since LruCache doesn't implement Debug
impl std::fmt::Debug for StyleEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StyleEngine")
            .field("cascade", &self.cascade)
            .field("computed", &self.computed)
            .field("tree_builder", &self.tree_builder)
            .field("config", &self.config)
            .field("cache", &"<LruCache>")
            .field("metrics", &self.metrics)
            .finish()
    }
}

/// Performance metrics for style operations
#[derive(Debug, Default)]
pub struct StyleMetrics {
    /// Total style computations performed
    pub computations_performed: u64,
    /// Total cascade time in milliseconds
    pub cascade_time_ms: u64,
    /// Total computed style generation time in milliseconds
    pub computed_style_time_ms: u64,
    /// Total style tree construction time in milliseconds
    pub tree_construction_time_ms: u64,
    /// Cache hit rate (0.0 to 1.0)
    pub cache_hit_rate: f64,
    /// Average computation time per element
    pub avg_computation_time_ms: f64,
}

/// Context for style computation operations
#[derive(Debug)]
pub struct StyleContext {
    /// Current processing stage
    pub stage: StyleStage,
    /// Element being processed
    pub current_element: Option<ElementId>,
    /// Inheritance chain from root to current element
    pub inheritance_chain: Vec<ElementId>,
    /// Active media queries
    pub media_context: MediaContext,
}

/// Style computation stages
#[derive(Debug, Clone, PartialEq)]
pub enum StyleStage {
    /// Cascade resolution stage
    Cascade,
    /// Computed style generation stage
    Computation,
    /// Style tree construction stage
    TreeConstruction,
    /// Style validation stage
    Validation,
}

/// Media query context for responsive styles
#[derive(Debug, Default)]
pub struct MediaContext {
    /// Viewport width in pixels
    pub viewport_width: f32,
    /// Viewport height in pixels
    pub viewport_height: f32,
    /// Device pixel ratio
    pub device_pixel_ratio: f32,
    /// Active media features
    pub media_features: HashMap<String, String>,
}

impl StyleEngine {
    /// Create a new style engine with the given configuration
    pub fn new(config: StyleConfig) -> Self {
        let cache_size = config.max_cache_size;
        
        Self {
            cascade: CascadeEngine::new(config.clone()),
            computed: ComputedStyleSystem::new(config.clone()),
            tree_builder: StyleTreeBuilder::new(config.clone()),
            config,
            cache: LruCache::new(cache_size),
            metrics: StyleMetrics::default(),
        }
    }

    /// Compute styles for all elements in the document
    /// 
    /// This is the main entry point for style computation. It performs CSS cascade,
    /// computes final styles for all elements, and returns a complete style set.
    pub fn compute_styles(
        &mut self,
        document: &ParsedDocument,
        stylesheets: &[Stylesheet],
    ) -> WebPdfResult<ComputedStyleSet> {
        let start_time = std::time::Instant::now();
        
        // Create cache key for memoization
        let cache_key = self.create_cache_key(document, stylesheets);
        
        // Check cache first
        if let Some(cached_styles) = self.cache.get(&cache_key) {
            self.metrics.cache_hit_rate = self.calculate_cache_hit_rate(true);
            return Ok(cached_styles.clone());
        }
        
        // Create style context
        let media_context = self.create_media_context();
        let mut context = StyleContext {
            stage: StyleStage::Cascade,
            current_element: None,
            inheritance_chain: Vec::new(),
            media_context,
        };
        
        // Step 1: Perform CSS cascade
        context.stage = StyleStage::Cascade;
        let cascade_start = std::time::Instant::now();
        let cascaded_styles = self.cascade.compute_cascade(document, stylesheets, &context)?;
        self.metrics.cascade_time_ms += cascade_start.elapsed().as_millis() as u64;
        
        // Step 2: Generate computed styles
        context.stage = StyleStage::Computation;
        let computed_start = std::time::Instant::now();
        let computed_styles = self.computed.generate_computed_styles(
            document,
            &cascaded_styles,
            &context,
        )?;
        self.metrics.computed_style_time_ms += computed_start.elapsed().as_millis() as u64;
        
        // Step 3: Validate computed styles
        context.stage = StyleStage::Validation;
        self.validate_computed_styles(&computed_styles)?;
        
        // Cache the result - using a default TTL
        self.cache.insert(cache_key, computed_styles.clone(), 1024); // Approximate size in bytes
        self.metrics.cache_hit_rate = self.calculate_cache_hit_rate(false);
        
        // Update metrics
        self.metrics.computations_performed += 1;
        let total_time = start_time.elapsed().as_millis() as u64;
        self.update_average_computation_time(total_time);
        
        Ok(computed_styles)
    }

    /// Build a style tree from computed styles
    /// 
    /// Creates a styled DOM tree that combines the document structure with
    /// computed styles for efficient layout and rendering operations.
    pub fn build_style_tree(
        &mut self,
        document: &ParsedDocument,
        computed_styles: &ComputedStyleSet,
    ) -> WebPdfResult<StyleTree> {
        let start_time = std::time::Instant::now();
        
        let context = StyleContext {
            stage: StyleStage::TreeConstruction,
            current_element: None,
            inheritance_chain: Vec::new(),
            media_context: self.create_media_context(),
        };
        
        let style_tree = self.tree_builder.build_tree(document, computed_styles, &context)?;
        
        self.metrics.tree_construction_time_ms += start_time.elapsed().as_millis() as u64;
        
        Ok(style_tree)
    }

    /// Update element style dynamically
    /// 
    /// Allows incremental style updates for interactive applications.
    /// Only recomputes styles for the affected element and its descendants.
    pub fn update_element_style(
        &mut self,
        element_id: ElementId,
        style_changes: &[Declaration],
        computed_styles: &mut ComputedStyleSet,
    ) -> WebPdfResult<()> {
        // Invalidate affected cache entries
        self.invalidate_cache_for_element(element_id);
        
        // Create context for the update
        let context = StyleContext {
            stage: StyleStage::Computation,
            current_element: Some(element_id),
            inheritance_chain: computed_styles.get_inheritance_chain(element_id),
            media_context: self.create_media_context(),
        };
        
        // Apply incremental update
        self.computed.update_element_computed_style(
            element_id,
            style_changes,
            computed_styles,
            &context,
        )?;
        
        Ok(())
    }

    /// Get current performance metrics
    pub fn metrics(&self) -> &StyleMetrics {
        &self.metrics
    }

    /// Reset performance metrics
    pub fn reset_metrics(&mut self) {
        self.metrics = StyleMetrics::default();
    }

    /// Clear the style computation cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }

    // Private helper methods

    fn create_cache_key(&self, document: &ParsedDocument, stylesheets: &[Stylesheet]) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        
        let mut hasher = DefaultHasher::new();
        
        // Hash document structure (simplified)
        document.metadata.stats.dom_node_count.hash(&mut hasher);
        document.metadata.stats.css_rule_count.hash(&mut hasher);
        
        // Hash stylesheets
        for stylesheet in stylesheets {
            stylesheet.rules.len().hash(&mut hasher);
            for rule in &stylesheet.rules {
                rule.selector.hash(&mut hasher);
                rule.specificity.hash(&mut hasher);
            }
        }
        
        format!("style_cache_{}", hasher.finish())
    }

    fn create_media_context(&self) -> MediaContext {
        MediaContext {
            viewport_width: self.config.viewport_width.unwrap_or(800.0),
            viewport_height: self.config.viewport_height.unwrap_or(600.0),
            device_pixel_ratio: 1.0,
            media_features: HashMap::new(),
        }
    }

    fn validate_computed_styles(&self, styles: &ComputedStyleSet) -> WebPdfResult<()> {
        // Validate that all computed styles are valid
        for (element_id, computed_style) in styles.styles() {
            if computed_style.properties.is_empty() {
                return Err(WebPdfError::StyleCascadeError {
                    message: format!("Empty computed style for element {}", element_id),
                });
            }
            
            // Validate individual properties
            for (property, value) in &computed_style.properties {
                if !self.is_valid_computed_value(property, value) {
                    return Err(WebPdfError::InvalidCssValue {
                        property: property.clone(),
                        value: value.to_string(),
                    });
                }
            }
        }
        
        Ok(())
    }

    fn is_valid_computed_value(&self, _property: &str, _value: &PropertyValue) -> bool {
        // Simplified validation - in production this would be more comprehensive
        true
    }

    fn calculate_cache_hit_rate(&mut self, was_hit: bool) -> f64 {
        // Simplified cache hit rate calculation
        if was_hit {
            (self.metrics.cache_hit_rate * 0.9) + 0.1
        } else {
            self.metrics.cache_hit_rate * 0.9
        }
    }

    fn update_average_computation_time(&mut self, time_ms: u64) {
        let count = self.metrics.computations_performed as f64;
        let current_total = self.metrics.avg_computation_time_ms * (count - 1.0);
        self.metrics.avg_computation_time_ms = (current_total + time_ms as f64) / count;
    }

    fn invalidate_cache_for_element(&mut self, _element_id: ElementId) {
        // For simplicity, clear entire cache when any element changes
        // In production, this would be more granular
        self.cache.clear();
    }
}

impl Default for StyleEngine {
    fn default() -> Self {
        Self::new(StyleConfig::default())
    }
}

impl StyleMetrics {
    /// Get total processing time across all operations
    pub fn total_time_ms(&self) -> u64 {
        self.cascade_time_ms + self.computed_style_time_ms + self.tree_construction_time_ms
    }

    /// Get detailed performance breakdown
    pub fn performance_breakdown(&self) -> HashMap<&'static str, u64> {
        let mut breakdown = HashMap::new();
        breakdown.insert("cascade", self.cascade_time_ms);
        breakdown.insert("computed_styles", self.computed_style_time_ms);
        breakdown.insert("tree_construction", self.tree_construction_time_ms);
        breakdown
    }
}

// Extension trait for StyleConfig to add style-specific defaults
impl StyleConfig {
    /// Get viewport width with fallback
    pub fn viewport_width(&self) -> f32 {
        self.viewport_width.unwrap_or(800.0)
    }

    /// Get viewport height with fallback
    pub fn viewport_height(&self) -> f32 {
        self.viewport_height.unwrap_or(600.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_style_engine_creation() {
        let config = StyleConfig::default();
        let engine = StyleEngine::new(config);
        assert_eq!(engine.metrics.computations_performed, 0);
    }

    #[test]
    fn test_style_metrics() {
        let metrics = StyleMetrics::default();
        assert_eq!(metrics.total_time_ms(), 0);
        
        let breakdown = metrics.performance_breakdown();
        assert_eq!(breakdown.get("cascade"), Some(&0));
    }

    #[test]
    fn test_media_context_creation() {
        let config = StyleConfig::default();
        let engine = StyleEngine::new(config);
        let context = engine.create_media_context();
        
        assert_eq!(context.viewport_width, 800.0);
        assert_eq!(context.device_pixel_ratio, 1.0);
    }
}