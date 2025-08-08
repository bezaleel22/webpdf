//! # Text Renderer Module
//!
//! This module implements advanced text rendering capabilities using Parley for text layout
//! and Krilla for PDF rendering, providing font management and typography features.

pub mod fonts;
pub mod measurement;
pub mod glyphs;

use crate::layout::LayoutNodeContext;
use crate::style::computed::{ComputedStyle, PropertyValue, ElementInfo};
use crate::utils::error::{WebPdfError, WebPdfResult};
use std::collections::HashMap;
use krilla::geom::Point;
use krilla::surface::Surface;
use parley::{LayoutContext, Layout, Alignment};
use parley::style::{StyleProperty, FontWeight};

pub use self::fonts::*;
pub use self::measurement::*;
pub use self::glyphs::*;

/// Text layout configuration
#[derive(Debug, Clone)]
pub struct TextLayout {
    /// Maximum width for text wrapping
    pub max_width: Option<f32>,
    /// Text alignment
    pub alignment: Alignment,
    /// Line height multiplier
    pub line_height: f32,
}

impl Default for TextLayout {
    fn default() -> Self {
        Self {
            max_width: None,
            alignment: Alignment::Start,
            line_height: 1.3,
        }
    }
}

/// Text rendering engine using Parley for layout and Krilla for PDF output
pub struct TextRenderer {
    /// Font manager for Parley/Krilla integration
    font_manager: FontManager,
    /// Parley layout context for text processing
    layout_context: LayoutContext<TextBrush>,
    /// Glyph renderer for handling glyph run rendering
    glyph_renderer: GlyphRenderer,
}

impl TextRenderer {
    /// Create a new text renderer
    pub fn new() -> Self {
        let font_manager = FontManager::new();
        let glyph_font_manager = FontManager::new(); // Separate instance for glyph renderer
        Self {
            font_manager,
            layout_context: LayoutContext::new(),
            glyph_renderer: GlyphRenderer::with_font_manager(glyph_font_manager),
        }
    }

    /// Render text to surface using computed styles
    pub fn render_text(
        &mut self,
        surface: &mut Surface,
        text: &str,
        position: Point,
        computed_style: &ComputedStyle,
        element_name: Option<&str>,
        layout_config: &TextLayout,
    ) -> WebPdfResult<()> {
        // Skip empty text
        if text.trim().is_empty() {
            return Ok(());
        }

        // Extract font properties from computed styles
        let font_descriptor = FontManager::create_font_descriptor_from_computed_style(computed_style);
        let font_size = FontManager::get_font_size_from_computed_style(computed_style);
        let text_color = FontManager::get_text_color_from_computed_style(computed_style);
        let is_bold = FontManager::is_bold_from_computed_style(computed_style, element_name);
        let is_italic = FontManager::is_italic_from_computed_style(computed_style, element_name);

        // Create Parley layout
        let parley_layout = self.create_parley_layout(
            text,
            font_size,
            &font_descriptor,
            text_color,
            is_bold,
            is_italic,
            layout_config,
        )?;

        // Render the layout
        self.render_parley_layout(surface, &parley_layout, position, text)?;

        Ok(())
    }

    /// Create a Parley layout from text and styling
    fn create_parley_layout(
        &mut self,
        text: &str,
        font_size: f32,
        font_descriptor: &FontDescriptor,
        text_color: [u8; 4],
        is_bold: bool,
        is_italic: bool,
        layout_config: &TextLayout,
    ) -> WebPdfResult<Layout<TextBrush>> {
        // Display scale for crisp text rendering
        const DISPLAY_SCALE: f32 = 1.0;
        const QUANTIZE: bool = true;

        // Create text brush
        let brush = TextBrush { color: text_color };

        // Get font stack before creating the mutable borrow
        let font_family = font_descriptor.family.clone();
        let font_stack = self.font_manager.create_font_stack(&font_family);

        // Create ranged builder
        let mut builder = self.layout_context.ranged_builder(
            self.font_manager.font_context_mut(),
            text,
            DISPLAY_SCALE,
            QUANTIZE,
        );

        // Set default styles
        builder.push_default(StyleProperty::Brush(brush));
        builder.push_default(StyleProperty::FontSize(font_size));
        builder.push_default(parley::LineHeight::FontSizeRelative(layout_config.line_height));

        // Apply the font stack
        builder.push_default(font_stack);

        // Font weight
        let weight = if is_bold {
            FontWeight::new(700.0)
        } else {
            FontWeight::new(font_descriptor.weight as f32)
        };
        builder.push_default(StyleProperty::FontWeight(weight));

        // Note: Parley italic support would be added here when available
        if is_italic {
            // FontStyle::Italic would be set here when Parley supports it
        }

        // Build layout
        let mut layout = builder.build(text);

        // Break lines and align
        layout.break_all_lines(layout_config.max_width);
        layout.align(layout_config.max_width, layout_config.alignment, Default::default());

        Ok(layout)
    }

    /// Render a Parley layout to Krilla surface
    fn render_parley_layout(
        &mut self,
        surface: &mut Surface,
        layout: &Layout<TextBrush>,
        base_position: Point,
        text_content: &str,
    ) -> WebPdfResult<()> {
        // Use the glyph renderer to handle the layout rendering
        let config = create_pdf_glyph_config();
        self.glyph_renderer.render_text_layout(surface, layout, base_position, text_content, &config)
    }

    /// Get mutable reference to font manager
    pub fn font_manager_mut(&mut self) -> &mut FontManager {
        &mut self.font_manager
    }

    /// Get reference to font manager
    pub fn font_manager(&self) -> &FontManager {
        &self.font_manager
    }

    /// Get reference to layout context
    pub fn layout_context(&self) -> &LayoutContext<TextBrush> {
        &self.layout_context
    }

    /// Get mutable reference to layout context
    pub fn layout_context_mut(&mut self) -> &mut LayoutContext<TextBrush> {
        &mut self.layout_context
    }

    /// Get mutable reference to glyph renderer
    pub fn glyph_renderer_mut(&mut self) -> &mut GlyphRenderer {
        &mut self.glyph_renderer
    }

    /// Get reference to glyph renderer
    pub fn glyph_renderer(&self) -> &GlyphRenderer {
        &self.glyph_renderer
    }
}

impl Default for TextRenderer {
    fn default() -> Self {
        Self::new()
    }
}

/// Create a text layout configuration from CSS properties
pub fn create_text_layout_from_style(computed_style: &ComputedStyle, max_width: Option<f32>) -> TextLayout {
    let alignment = if let Some(PropertyValue::String(text_align)) = computed_style.properties.get("text-align") {
        match text_align.as_str() {
            "center" => Alignment::Middle,
            "right" => Alignment::End,
            _ => Alignment::Start,
        }
    } else {
        Alignment::Start
    };

    let line_height = if let Some(PropertyValue::String(line_height_str)) = computed_style.properties.get("line-height") {
        if line_height_str == "normal" {
            1.3
        } else if let Ok(multiplier) = line_height_str.parse::<f32>() {
            multiplier.max(1.0).min(3.0) // Clamp to reasonable range
        } else {
            1.3 // Default
        }
    } else {
        1.3
    };

    TextLayout {
        max_width,
        alignment,
        line_height,
    }
}

/// Global text renderer instance
use std::sync::{Mutex, OnceLock};
static TEXT_RENDERER: OnceLock<Mutex<TextRenderer>> = OnceLock::new();

/// Get the global text renderer
pub fn get_text_renderer() -> &'static Mutex<TextRenderer> {
    TEXT_RENDERER.get_or_init(|| Mutex::new(TextRenderer::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_renderer_creation() {
        let renderer = TextRenderer::new();
        assert!(true); // Just test that it creates without panic
    }

    #[test]
    fn test_text_layout_default() {
        let layout = TextLayout::default();
        assert_eq!(layout.line_height, 1.3);
        assert!(layout.max_width.is_none());
    }

    #[test]
    fn test_create_text_layout_from_style() {
        // Create a basic ComputedStyle for testing
        let style = ComputedStyle {
            element_id: 0,
            properties: HashMap::new(),
            element_info: ElementInfo {
                tag_name: "test".to_string(),
                id: None,
                classes: vec![],
                attributes: HashMap::new(),
            },
            specificity_map: HashMap::new(),
        };
        let layout = create_text_layout_from_style(&style, Some(200.0));
        assert_eq!(layout.max_width, Some(200.0));
        assert_eq!(layout.line_height, 1.3);
    }
}