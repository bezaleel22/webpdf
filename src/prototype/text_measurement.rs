//! Step 5: Text measurement using Parley
//!
//! This module provides text measurement functionality for the layout engine.
//! It uses Parley to measure text content under given constraints, which is
//! essential for proper layout calculation of text nodes.

use parley::{FontContext, LayoutContext, LineHeight};
use parley::layout::Alignment;
use parley::style::{FontStack, FontWeight, StyleProperty};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use taffy::Size;

#[derive(Clone, Copy, Debug, PartialEq)]
/// Text brush for rendering styled text
pub struct TextBrush {
    /// RGBA color values for text rendering
    pub color: [u8; 4],
}

impl Default for TextBrush {
    fn default() -> Self {
        Self {
            color: [0, 0, 0, 255], // Black
        }
    }
}

/// Text measurement utility for calculating text dimensions
pub struct TextMeasurer {
    font_cx: FontContext,
    layout_cx: LayoutContext<TextBrush>,
}

impl Default for TextMeasurer {
    fn default() -> Self {
        Self::new()
    }
}

impl TextMeasurer {
    /// Create a new text measurer instance
    pub fn new() -> Self {
        Self {
            font_cx: FontContext::new(),
            layout_cx: LayoutContext::new(),
        }
    }

    /// Measure text given constraints and return the size it would occupy
    pub fn measure_text(
        &mut self,
        text: &str,
        max_width: Option<f32>,
        font_size: f32,
        font_family: &str,
        font_weight: Option<f32>,
        text_color: Option<[u8; 4]>,
    ) -> Size<f32> {
        // Handle empty text
        if text.trim().is_empty() {
            return Size {
                width: 0.0,
                height: font_size * 1.3, // Better default line height
            };
        }

        // Display scale for crisp text rendering
        const DISPLAY_SCALE: f32 = 1.0;
        const QUANTIZE: bool = true; // Align to pixel boundaries for crisp text

        // Create text brush with proper color
        let brush = TextBrush {
            color: text_color.unwrap_or([0, 0, 0, 255]),
        };

        // Create a ranged builder with improved styling
        let mut builder = self.layout_cx.ranged_builder(&mut self.font_cx, text, DISPLAY_SCALE, QUANTIZE);

        // Set comprehensive default styles
        builder.push_default(StyleProperty::Brush(brush));
        builder.push_default(StyleProperty::FontSize(font_size));
        builder.push_default(LineHeight::FontSizeRelative(1.3)); // Better line spacing
        
        // Handle font family
        let font_stack = if font_family.is_empty() || font_family == "Arial" {
            FontStack::from("system-ui") // Use system font as fallback
        } else {
            FontStack::from(font_family)
        };
        builder.push_default(font_stack);

        // Handle font weight if specified
        if let Some(weight) = font_weight {
            builder.push_default(StyleProperty::FontWeight(FontWeight::new(weight)));
        }
        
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

        Size {
            width: width.max(0.0),
            height: height.max(font_size * 1.3), // Match line height
        }
    }

    /// Create a layout for text with complete styling - useful for rendering
    pub fn create_layout(
        &mut self,
        text: &str,
        max_width: Option<f32>,
        font_size: f32,
        font_family: &str,
        font_weight: Option<f32>,
        text_color: Option<[u8; 4]>,
        is_bold: bool,
        is_italic: bool,
    ) -> parley::Layout<TextBrush> {
        // Display scale for crisp text rendering
        const DISPLAY_SCALE: f32 = 1.0;
        const QUANTIZE: bool = true;

        // Create text brush
        let brush = TextBrush {
            color: text_color.unwrap_or([0, 0, 0, 255]),
        };

        // Create a ranged builder
        let mut builder = self.layout_cx.ranged_builder(&mut self.font_cx, text, DISPLAY_SCALE, QUANTIZE);

        // Set default styles
        builder.push_default(StyleProperty::Brush(brush));
        builder.push_default(StyleProperty::FontSize(font_size));
        builder.push_default(LineHeight::FontSizeRelative(1.3));
        
        // Font family
        let font_stack = if font_family.is_empty() || font_family == "Arial" {
            FontStack::from("system-ui")
        } else {
            FontStack::from(font_family)
        };
        builder.push_default(font_stack);

        // Font weight
        let weight = if is_bold {
            600.0
        } else {
            font_weight.unwrap_or(400.0)
        };
        builder.push_default(StyleProperty::FontWeight(FontWeight::new(weight)));

        // Italic style (Parley doesn't have a direct italic property, but we can note it)
        if is_italic {
            // In a full implementation, we would use FontStyle::Italic
            // For now, we'll just note that italic was requested
        }
        
        // Build the layout
        let mut layout = builder.build(text);
        
        // Break lines and align
        layout.break_all_lines(max_width);
        layout.align(max_width, Alignment::Start, Default::default());

        layout
    }
}

/// Create a global text measurer instance
static TEXT_MEASURER: OnceLock<Mutex<TextMeasurer>> = OnceLock::new();

/// Get or create the global text measurer
pub fn get_text_measurer() -> &'static Mutex<TextMeasurer> {
    TEXT_MEASURER.get_or_init(|| Mutex::new(TextMeasurer::new()))
}

/// Measure function for Taffy - this is the closure we'll pass to compute_layout_with_measure
pub fn measure_function(
    known_dimensions: Size<Option<f32>>,
    available_space: Size<taffy::AvailableSpace>,
    _node_id: taffy::NodeId,
    node_context: Option<&mut super::taffy_layout::NodeContext>,
    _style: &taffy::Style,
) -> Size<f32> {
    // Only measure text nodes
    if let Some(super::taffy_layout::NodeContext::Text(text)) = node_context {
        let measurer_mutex = get_text_measurer();
        let mut measurer = measurer_mutex.lock().unwrap();
        
        // Determine constraints
        let max_width = match available_space.width {
            taffy::AvailableSpace::Definite(w) => Some(w),
            _ => known_dimensions.width,
        };

        // Get font properties from style (with defaults for text measurement)
        let font_size = 16.0; // Default font size for measurement
        let font_family = "Arial"; // Default font family for measurement
        let font_weight = None; // Default font weight for measurement
        let text_color = None; // Could be enhanced to read from CSS

        let measured_size = measurer.measure_text(text, max_width, font_size, font_family, font_weight, text_color);
        
        // Debug output to see what we're measuring
        println!("Measuring text: '{}' -> width: {:.1}, height: {:.1}", 
                 text.chars().take(20).collect::<String>(), 
                 measured_size.width, 
                 measured_size.height);
        
        measured_size
    } else {
        // For non-text nodes, return zero size (they'll be handled by their children)
        Size::ZERO
    }
}

/// Get font family from computed styles, with fallback
pub fn _get_font_family(computed_styles: &HashMap<String, String>) -> String {
    computed_styles
        .get("font-family")
        .map(|f| f.replace("\"", "").replace("'", ""))
        .unwrap_or_else(|| "Arial".to_string())
}

/// Get font size from computed styles, with fallback
pub fn _get_font_size(computed_styles: &HashMap<String, String>) -> f32 {
    computed_styles
        .get("font-size")
        .and_then(|s| {
            if s.ends_with("px") {
                s.trim_end_matches("px").parse::<f32>().ok()
            } else if s.ends_with("pt") {
                s.trim_end_matches("pt").parse::<f32>().map(|pt| pt * 1.33).ok()
            } else {
                s.parse::<f32>().ok()
            }
        })
        .unwrap_or(16.0) // Default font size
}
