//! # Text Layout System
//! 
//! This module provides comprehensive text measurement and layout capabilities
//! using Parley integration for advanced typography features.

use crate::style::{ComputedStyle, PropertyValue};
use crate::style::computed::LengthUnit;
use crate::utils::{WebPdfError, WebPdfResult, config::LayoutConfig};
use parley::{FontContext, LayoutContext, Layout, LineHeight};
use parley::layout::Alignment;
use parley::style::{FontStack, FontWeight, StyleProperty};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use taffy::Size;

/// Text brush for styled text rendering
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextBrush {
    /// RGBA color values
    pub color: [u8; 4],
    /// Opacity (0.0 to 1.0)
    pub opacity: f32,
}

impl Default for TextBrush {
    fn default() -> Self {
        Self {
            color: [0, 0, 0, 255], // Black
            opacity: 1.0,
        }
    }
}

/// Font metrics for text measurement
#[derive(Debug, Clone, PartialEq)]
pub struct FontMetrics {
    /// Font size in pixels
    pub font_size: f32,
    /// Line height in pixels
    pub line_height: f32,
    /// Ascent from baseline
    pub ascent: f32,
    /// Descent from baseline
    pub descent: f32,
    /// Leading (line spacing)
    pub leading: f32,
    /// Character width for monospace fonts
    pub char_width: Option<f32>,
}

impl Default for FontMetrics {
    fn default() -> Self {
        Self {
            font_size: 16.0,
            line_height: 20.8, // 1.3 * font_size
            ascent: 12.8,
            descent: 4.0,
            leading: 4.8,
            char_width: None,
        }
    }
}

/// Text layout result containing positioned text
#[derive(Clone)]
pub struct TextLayout {
    /// Parley layout containing the shaped and positioned text
    pub layout: Layout<TextBrush>,
    /// Font metrics used for this layout
    pub font_metrics: FontMetrics,
    /// Text content
    pub text: String,
    /// Final computed size
    pub size: Size<f32>,
}

/// Text measurement utility for calculating text dimensions
pub struct TextMeasurer {
    /// Font context for font database
    font_cx: FontContext,
    /// Layout context for reusable allocations
    layout_cx: LayoutContext<TextBrush>,
    /// Configuration
    config: LayoutConfig,
    /// Measurement cache
    cache: HashMap<String, Size<f32>>,
}

impl std::fmt::Debug for TextMeasurer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextMeasurer")
            .field("config", &self.config)
            .field("cache_size", &self.cache.len())
            .finish()
    }
}

impl TextMeasurer {
    /// Create a new text measurer instance
    pub fn new(config: LayoutConfig) -> Self {
        Self {
            font_cx: FontContext::new(),
            layout_cx: LayoutContext::new(),
            config,
            cache: HashMap::new(),
        }
    }

    /// Measure text given constraints and return the size it would occupy
    pub fn measure_text(
        &mut self,
        text: &str,
        computed_style: &ComputedStyle,
        max_width: Option<f32>,
    ) -> WebPdfResult<Size<f32>> {
        // Handle empty text
        if text.trim().is_empty() {
            let font_size = self.extract_font_size(computed_style);
            return Ok(Size {
                width: 0.0,
                height: font_size * 1.3, // Default line height
            });
        }

        // Create cache key
        let cache_key = self.create_cache_key(text, computed_style, max_width);
        if let Some(cached_size) = self.cache.get(&cache_key) {
            return Ok(*cached_size);
        }

        // Extract style properties
        let font_size = self.extract_font_size(computed_style);
        let font_family = self.extract_font_family(computed_style);
        let font_weight = self.extract_font_weight(computed_style);
        let text_color = self.extract_text_color(computed_style);

        // Display scale for crisp text rendering
        const DISPLAY_SCALE: f32 = 1.0;
        const QUANTIZE: bool = true; // Align to pixel boundaries for crisp text

        // Create text brush
        let brush = TextBrush {
            color: text_color,
            opacity: 1.0,
        };

        // Create a ranged builder with improved styling
        let mut builder = self.layout_cx.ranged_builder(
            &mut self.font_cx, 
            text, 
            DISPLAY_SCALE, 
            QUANTIZE
        );

        // Set comprehensive default styles
        builder.push_default(StyleProperty::Brush(brush));
        builder.push_default(StyleProperty::FontSize(font_size));
        builder.push_default(LineHeight::FontSizeRelative(1.3)); // Better line spacing
        
        // Handle font family
        let font_stack = if font_family.is_empty() || font_family == "Arial" {
            FontStack::from("system-ui") // Use system font as fallback
        } else {
            FontStack::from(font_family.as_str())
        };
        builder.push_default(font_stack);

        // Handle font weight
        builder.push_default(StyleProperty::FontWeight(FontWeight::new(font_weight)));
        
        // Build the layout
        let mut layout = builder.build(text);
        
        // Break lines according to width constraint
        layout.break_all_lines(max_width);

        // Align text (start alignment is most common for documents)
        layout.align(max_width, Alignment::Start, Default::default());

        // Calculate the actual dimensions
        let width = if let Some(max_w) = max_width {
            layout.width().min(max_w)
        } else {
            layout.width()
        };
        
        let height = layout.height();

        let result_size = Size {
            width: width.max(0.0),
            height: height.max(font_size * 1.3), // Match line height
        };

        // Cache the result
        self.cache.insert(cache_key, result_size);

        Ok(result_size)
    }

    /// Create a layout for text with complete styling - useful for rendering
    pub fn create_layout(
        &mut self,
        text: &str,
        computed_style: &ComputedStyle,
        max_width: Option<f32>,
    ) -> WebPdfResult<TextLayout> {
        // Extract style properties
        let font_size = self.extract_font_size(computed_style);
        let font_family = self.extract_font_family(computed_style);
        let font_weight = self.extract_font_weight(computed_style);
        let text_color = self.extract_text_color(computed_style);

        // Display scale for crisp text rendering
        const DISPLAY_SCALE: f32 = 1.0;
        const QUANTIZE: bool = true;

        // Create text brush
        let brush = TextBrush {
            color: text_color,
            opacity: 1.0,
        };

        // Create a ranged builder
        let mut builder = self.layout_cx.ranged_builder(
            &mut self.font_cx, 
            text, 
            DISPLAY_SCALE, 
            QUANTIZE
        );

        // Set default styles
        builder.push_default(StyleProperty::Brush(brush));
        builder.push_default(StyleProperty::FontSize(font_size));
        builder.push_default(LineHeight::FontSizeRelative(1.3));
        
        // Font family
        let font_stack = if font_family.is_empty() || font_family == "Arial" {
            FontStack::from("system-ui")
        } else {
            FontStack::from(font_family.as_str())
        };
        builder.push_default(font_stack);

        // Font weight
        builder.push_default(StyleProperty::FontWeight(FontWeight::new(font_weight)));
        
        // Build the layout
        let mut layout = builder.build(text);
        
        // Break lines and align
        layout.break_all_lines(max_width);
        layout.align(max_width, Alignment::Start, Default::default());

        // Create font metrics
        let font_metrics = FontMetrics {
            font_size,
            line_height: font_size * 1.3,
            ascent: font_size * 0.8,
            descent: font_size * 0.2,
            leading: font_size * 0.3,
            char_width: None, // Not applicable for proportional fonts
        };

        let final_size = Size {
            width: layout.width(),
            height: layout.height(),
        };

        Ok(TextLayout {
            layout,
            font_metrics,
            text: text.to_string(),
            size: final_size,
        })
    }

    /// Clear the measurement cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }

    /// Get cache statistics
    pub fn cache_stats(&self) -> (usize, usize) {
        (self.cache.len(), self.cache.capacity())
    }

    // Private helper methods

    fn extract_font_size(&self, computed_style: &ComputedStyle) -> f32 {
        computed_style.properties
            .get("font-size")
            .and_then(|value| match value {
                PropertyValue::Length(size, unit) => {
                    match unit {
                        LengthUnit::Px => Some(*size),
                        LengthUnit::Pt => Some(*size * 1.333), // pt to px conversion
                        LengthUnit::Em => Some(*size * 16.0), // Default em to px
                        LengthUnit::Rem => Some(*size * 16.0), // Default rem to px
                        _ => Some(*size),
                    }
                }
                PropertyValue::String(s) => s.parse::<f32>().ok(),
                _ => None,
            })
            .unwrap_or(16.0) // Default font size
    }

    fn extract_font_family(&self, computed_style: &ComputedStyle) -> String {
        computed_style.properties
            .get("font-family")
            .and_then(|value| match value {
                PropertyValue::String(family) => Some(family.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "serif".to_string())
    }

    fn extract_font_weight(&self, computed_style: &ComputedStyle) -> f32 {
        computed_style.properties
            .get("font-weight")
            .and_then(|value| match value {
                PropertyValue::String(weight) => {
                    match weight.as_str() {
                        "normal" => Some(400.0),
                        "bold" => Some(700.0),
                        "lighter" => Some(300.0),
                        "bolder" => Some(600.0),
                        _ => weight.parse::<f32>().ok(),
                    }
                }
                PropertyValue::Length(weight, _) => Some(*weight),
                _ => None,
            })
            .unwrap_or(400.0) // Normal weight
    }

    fn extract_text_color(&self, computed_style: &ComputedStyle) -> [u8; 4] {
        computed_style.properties
            .get("color")
            .and_then(|value| match value {
                PropertyValue::String(color) => self.parse_color(color),
                _ => None,
            })
            .unwrap_or([0, 0, 0, 255]) // Default black
    }

    fn parse_color(&self, color: &str) -> Option<[u8; 4]> {
        // Simple color parsing - in production this would be more comprehensive
        match color {
            "#000000" | "#000" | "black" => Some([0, 0, 0, 255]),
            "#ffffff" | "#fff" | "white" => Some([255, 255, 255, 255]),
            "#ff0000" | "#f00" | "red" => Some([255, 0, 0, 255]),
            "#00ff00" | "#0f0" | "green" => Some([0, 255, 0, 255]),
            "#0000ff" | "#00f" | "blue" => Some([0, 0, 255, 255]),
            _ => {
                // Try to parse hex color
                if color.starts_with('#') && color.len() == 7 {
                    let hex = &color[1..];
                    if let (Ok(r), Ok(g), Ok(b)) = (
                        u8::from_str_radix(&hex[0..2], 16),
                        u8::from_str_radix(&hex[2..4], 16),
                        u8::from_str_radix(&hex[4..6], 16),
                    ) {
                        return Some([r, g, b, 255]);
                    }
                }
                None
            }
        }
    }

    fn create_cache_key(&self, text: &str, computed_style: &ComputedStyle, max_width: Option<f32>) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        max_width.map(|w| w.to_bits()).hash(&mut hasher);
        
        // Hash relevant style properties
        for (key, value) in &computed_style.properties {
            if matches!(key.as_str(), "font-size" | "font-family" | "font-weight" | "color") {
                key.hash(&mut hasher);
                value.to_string().hash(&mut hasher);
            }
        }
        
        format!("text_cache_{}", hasher.finish())
    }
}

/// Create a global text measurer instance
static TEXT_MEASURER: OnceLock<Mutex<TextMeasurer>> = OnceLock::new();

/// Get or create the global text measurer
pub fn get_text_measurer() -> &'static Mutex<TextMeasurer> {
    TEXT_MEASURER.get_or_init(|| {
        let config = LayoutConfig::default();
        Mutex::new(TextMeasurer::new(config))
    })
}

/// Measure function for Taffy - this is the closure we'll pass to compute_layout_with_measure
pub fn measure_function(
    known_dimensions: Size<Option<f32>>,
    available_space: Size<taffy::AvailableSpace>,
    _node_id: taffy::NodeId,
    node_context: Option<&mut super::LayoutNodeContext>,
    _style: &taffy::Style,
) -> Size<f32> {
    // Only measure text nodes
    if let Some(context) = node_context {
        if let super::LayoutNodeType::Text { trimmed, .. } = &context.node_type {
            let measurer_mutex = get_text_measurer();
            let mut measurer = measurer_mutex.lock().unwrap();
            
            // Determine constraints
            let max_width = match available_space.width {
                taffy::AvailableSpace::Definite(w) => Some(w),
                _ => known_dimensions.width,
            };

            let measured_size = measurer.measure_text(trimmed, &context.computed_style, max_width)
                .unwrap_or_else(|_| Size::ZERO);
            
            return measured_size;
        }
    }
    
    // For non-text nodes, return zero size
    Size::ZERO
}

impl TextLayout {
    /// Get the number of lines in this text layout
    pub fn line_count(&self) -> usize {
        self.layout.lines().count()
    }

    /// Get the width of the text layout
    pub fn width(&self) -> f32 {
        self.layout.width()
    }

    /// Get the height of the text layout
    pub fn height(&self) -> f32 {
        self.layout.height()
    }

    /// Check if the text was truncated due to width constraints
    pub fn is_truncated(&self) -> bool {
        // Simple heuristic - if we have multiple lines and they're all full width,
        // the text might be truncated. In a full implementation, this would be more accurate.
        self.line_count() > 1
    }

    /// Get font metrics for this layout
    pub fn font_metrics(&self) -> &FontMetrics {
        &self.font_metrics
    }
}

impl FontMetrics {
    /// Create font metrics from font size
    pub fn from_font_size(font_size: f32) -> Self {
        Self {
            font_size,
            line_height: font_size * 1.3,
            ascent: font_size * 0.8,
            descent: font_size * 0.2,
            leading: font_size * 0.3,
            char_width: None,
        }
    }

    /// Get the total line height (ascent + descent + leading)
    pub fn total_height(&self) -> f32 {
        self.line_height
    }

    /// Get the baseline offset from the top
    pub fn baseline_offset(&self) -> f32 {
        self.ascent
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::computed::{ComputedStyle, ElementInfo};
    use std::collections::HashMap;

    fn create_test_style() -> ComputedStyle {
        let mut properties = HashMap::new();
        properties.insert("font-size".to_string(), PropertyValue::Length(16.0, LengthUnit::Px));
        properties.insert("font-family".to_string(), PropertyValue::String("Arial".to_string()));
        properties.insert("color".to_string(), PropertyValue::String("#000000".to_string()));
        
        ComputedStyle {
            element_id: 0,
            properties,
            element_info: ElementInfo {
                tag_name: "text".to_string(),
                id: None,
                classes: Vec::new(),
                attributes: HashMap::new(),
            },
            specificity_map: HashMap::new(),
        }
    }

    #[test]
    fn test_text_measurer_creation() {
        let config = LayoutConfig::default();
        let measurer = TextMeasurer::new(config);
        assert_eq!(measurer.cache.len(), 0);
    }

    #[test]
    fn test_measure_empty_text() {
        let config = LayoutConfig::default();
        let mut measurer = TextMeasurer::new(config);
        let style = create_test_style();
        
        let size = measurer.measure_text("", &style, None).unwrap();
        assert_eq!(size.width, 0.0);
        assert!(size.height > 0.0); // Should have some height for line spacing
    }

    #[test]
    fn test_font_metrics() {
        let metrics = FontMetrics::from_font_size(16.0);
        assert_eq!(metrics.font_size, 16.0);
        assert_eq!(metrics.line_height, 20.8);
        assert_eq!(metrics.total_height(), 20.8);
    }

    #[test]
    fn test_color_parsing() {
        let config = LayoutConfig::default();
        let measurer = TextMeasurer::new(config);
        
        assert_eq!(measurer.parse_color("#000000"), Some([0, 0, 0, 255]));
        assert_eq!(measurer.parse_color("#ffffff"), Some([255, 255, 255, 255]));
        assert_eq!(measurer.parse_color("black"), Some([0, 0, 0, 255]));
        assert_eq!(measurer.parse_color("invalid"), None);
    }

    #[test]
    fn test_text_brush_default() {
        let brush = TextBrush::default();
        assert_eq!(brush.color, [0, 0, 0, 255]);
        assert_eq!(brush.opacity, 1.0);
    }
}