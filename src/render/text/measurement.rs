//! Text measurement functionality using Parley for layout calculations
//!
//! This module provides text measurement capabilities for the layout engine,
//! allowing accurate text sizing calculations for PDF rendering.

use crate::style::computed::{ComputedStyle, PropertyValue};
use crate::utils::error::{WebPdfError, WebPdfResult};
use super::fonts::{FontManager, FontDescriptor, TextBrush};
use parley::{LayoutContext, Layout, Alignment};
use parley::style::{StyleProperty, FontWeight, GenericFamily};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// Text measurement utility for layout calculations
pub struct TextMeasurer {
    /// Font manager reference
    font_manager: FontManager,
    /// Parley layout context
    layout_context: LayoutContext<TextBrush>,
}

/// Cached measurement result
#[derive(Debug, Clone)]
pub struct CachedMeasurement {
    /// Measured dimensions
    pub size: taffy::Size<f32>,
    /// Font size used for measurement
    pub font_size: f32,
    /// Maximum width constraint
    pub max_width: Option<f32>,
    /// Timestamp for cache invalidation
    pub timestamp: std::time::Instant,
}

/// Text measurement cache
#[derive(Debug)]
pub struct MeasurementCache {
    /// Cached measurements
    cache: std::sync::Arc<std::sync::Mutex<HashMap<String, CachedMeasurement>>>,
    /// Maximum cache size
    max_size: usize,
}

impl TextMeasurer {
    /// Create a new text measurer
    pub fn new() -> Self {
        Self {
            font_manager: FontManager::new(),
            layout_context: LayoutContext::new(),
        }
    }

    /// Measure text dimensions for layout calculations
    pub fn measure_text(
        &mut self,
        text: &str,
        computed_style: &ComputedStyle,
        max_width: Option<f32>,
    ) -> taffy::Size<f32> {
        // Handle empty text
        if text.trim().is_empty() {
            let font_size = FontManager::get_font_size_from_computed_style(computed_style);
            return taffy::Size {
                width: 0.0,
                height: font_size * 1.3, // Default line height
            };
        }

        // Extract font properties
        let font_descriptor = FontManager::create_font_descriptor_from_computed_style(computed_style);
        let font_size = FontManager::get_font_size_from_computed_style(computed_style);
        let text_color = FontManager::get_text_color_from_computed_style(computed_style);

        // Create layout
        if let Ok(layout) = self.create_measurement_layout(
            text,
            font_size,
            &font_descriptor,
            text_color,
            max_width,
        ) {
            let width = if let Some(max_w) = max_width {
                layout.width().min(max_w)
            } else {
                layout.width()
            };

            taffy::Size {
                width: width.max(0.0),
                height: layout.height().max(font_size * 1.3),
            }
        } else {
            // Fallback measurement
            taffy::Size {
                width: text.len() as f32 * font_size * 0.6, // Rough estimation
                height: font_size * 1.3,
            }
        }
    }

    /// Create a Parley layout for measurement purposes
    fn create_measurement_layout(
        &mut self,
        text: &str,
        font_size: f32,
        font_descriptor: &FontDescriptor,
        text_color: [u8; 4],
        max_width: Option<f32>,
    ) -> WebPdfResult<Layout<TextBrush>> {
        const DISPLAY_SCALE: f32 = 1.0;
        const QUANTIZE: bool = true;

        let brush = TextBrush { color: text_color };

        let mut builder = self.layout_context.ranged_builder(
            self.font_manager.font_context_mut(),
            text,
            DISPLAY_SCALE,
            QUANTIZE,
        );

        // Set styles
        builder.push_default(StyleProperty::Brush(brush));
        builder.push_default(StyleProperty::FontSize(font_size));
        builder.push_default(parley::LineHeight::FontSizeRelative(1.3));

        // TODO: Implement proper font family handling
        // let font_family = self.font_manager.get_font_family(font_descriptor);
        builder.push_default(GenericFamily::SystemUi);

        let weight = FontWeight::new(font_descriptor.weight as f32);
        builder.push_default(StyleProperty::FontWeight(weight));

        // Build and process layout
        let mut layout = builder.build(text);
        layout.break_all_lines(max_width);
        layout.align(max_width, Alignment::Start, Default::default());

        Ok(layout)
    }

    /// Measure text with caching support
    pub fn measure_text_cached(
        &mut self,
        text: &str,
        computed_style: &ComputedStyle,
        max_width: Option<f32>,
        cache: &mut MeasurementCache,
    ) -> taffy::Size<f32> {
        // Create cache key
        let cache_key = self.create_cache_key(text, computed_style, max_width);
        
        // Check cache first
        if let Some(cached) = cache.get(&cache_key) {
            // Cache hit - check if still valid (cache for 5 minutes)
            if cached.timestamp.elapsed().as_secs() < 300 {
                return cached.size;
            }
        }

        // Cache miss or expired - measure and cache
        let size = self.measure_text(text, computed_style, max_width);
        let font_size = FontManager::get_font_size_from_computed_style(computed_style);
        
        cache.insert(cache_key, CachedMeasurement {
            size,
            font_size,
            max_width,
            timestamp: std::time::Instant::now(),
        });

        size
    }

    /// Create a cache key for measurement caching
    fn create_cache_key(
        &self,
        text: &str,
        computed_style: &ComputedStyle,
        max_width: Option<f32>,
    ) -> String {
        let font_family = computed_style.properties.get("font-family")
            .map(|v| match v {
                PropertyValue::String(s) => s.as_str(),
                _ => "system-ui",
            }).unwrap_or("system-ui");
        let font_size = computed_style.properties.get("font-size")
            .map(|v| match v {
                PropertyValue::String(s) => s.as_str(),
                _ => "16px",
            }).unwrap_or("16px");
        let font_weight = computed_style.properties.get("font-weight")
            .map(|v| match v {
                PropertyValue::String(s) => s.as_str(),
                _ => "400",
            }).unwrap_or("400");
        
        format!(
            "{}|{}|{}|{}|{:?}",
            text,
            font_family,
            font_size,
            font_weight,
            max_width
        )
    }
}

impl Default for TextMeasurer {
    fn default() -> Self {
        Self::new()
    }
}

impl MeasurementCache {
    /// Create a new measurement cache
    pub fn new(max_size: usize) -> Self {
        Self {
            cache: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
            max_size,
        }
    }

    /// Get a cached measurement
    pub fn get(&self, key: &str) -> Option<CachedMeasurement> {
        self.cache.lock().unwrap().get(key).cloned()
    }

    /// Insert a measurement into the cache
    pub fn insert(&mut self, key: String, measurement: CachedMeasurement) {
        let mut cache = self.cache.lock().unwrap();
        
        // Clean up old entries if cache is full
        if cache.len() >= self.max_size {
            self.cleanup_old_entries(&mut cache);
        }
        
        cache.insert(key, measurement);
    }

    /// Clean up old cache entries
    fn cleanup_old_entries(&self, cache: &mut HashMap<String, CachedMeasurement>) {
        let now = std::time::Instant::now();
        let cutoff = std::time::Duration::from_secs(300); // 5 minutes
        
        cache.retain(|_, measurement| now.duration_since(measurement.timestamp) < cutoff);
    }

    /// Clear the entire cache
    pub fn clear(&mut self) {
        self.cache.lock().unwrap().clear();
    }

    /// Get cache statistics
    pub fn stats(&self) -> CacheStats {
        let cache = self.cache.lock().unwrap();
        CacheStats {
            size: cache.len(),
            max_size: self.max_size,
        }
    }
}

impl Default for MeasurementCache {
    fn default() -> Self {
        Self::new(1000) // Default cache size
    }
}

/// Cache statistics
#[derive(Debug, Clone)]
pub struct CacheStats {
    pub size: usize,
    pub max_size: usize,
}

/// Global text measurer instance for layout calculations
static TEXT_MEASURER: OnceLock<Mutex<TextMeasurer>> = OnceLock::new();

/// Get the global text measurer
pub fn get_text_measurer() -> &'static Mutex<TextMeasurer> {
    TEXT_MEASURER.get_or_init(|| Mutex::new(TextMeasurer::new()))
}

/// Measure function for Taffy layout engine integration
pub fn measure_function(
    known_dimensions: taffy::Size<Option<f32>>,
    available_space: taffy::Size<taffy::AvailableSpace>,
    _node_id: taffy::NodeId,
    node_context: Option<&mut crate::layout::LayoutNodeContext>,
    _style: &taffy::Style,
) -> taffy::Size<f32> {
    // Only measure text nodes
    if let Some(layout_node) = node_context {
        // Extract text content from layout node type
        let text = match &layout_node.node_type {
            crate::layout::LayoutNodeType::Text { content, .. } => Some(content.as_str()),
            _ => None,
        };
        
        if let Some(text) = text {
            let measurer_mutex = get_text_measurer();
            let mut measurer = measurer_mutex.lock().unwrap();
            
            // Determine constraints
            let max_width = match available_space.width {
                taffy::AvailableSpace::Definite(w) => Some(w),
                _ => known_dimensions.width,
            };

            // Get computed style from layout node
            // Use the computed style from the layout node
            let computed_style = &layout_node.computed_style;
            if true { // Always have computed style
                return measurer.measure_text(text, computed_style, max_width);
            } else {
                // Create default computed style for measurement
                // Create a minimal default style for text measurement
                let computed_style = &layout_node.computed_style;
                let default_style = computed_style; // Use the existing computed style
                return measurer.measure_text(text, &default_style, max_width);
            }
        }
    }
    
    // For non-text nodes, return zero size
    taffy::Size::ZERO
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_measurer_creation() {
        let measurer = TextMeasurer::new();
        assert!(true); // Just test that it creates without panic
    }

    #[test]
    fn test_measurement_cache() {
        let mut cache = MeasurementCache::new(10);
        let measurement = CachedMeasurement {
            size: taffy::Size { width: 100.0, height: 20.0 },
            font_size: 16.0,
            max_width: None,
            timestamp: std::time::Instant::now(),
        };
        
        cache.insert("test".to_string(), measurement.clone());
        let retrieved = cache.get("test");
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().size.width, 100.0);
    }

    #[test]
    fn test_cache_stats() {
        let cache = MeasurementCache::new(100);
        let stats = cache.stats();
        assert_eq!(stats.max_size, 100);
        assert_eq!(stats.size, 0);
    }
}