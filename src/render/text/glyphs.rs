//! Glyph rendering functionality using Parley and Krilla
//!
//! This module handles the conversion of Parley glyph runs to Krilla glyph rendering,
//! managing font caching and glyph positioning for PDF output.

use crate::utils::error::{WebPdfError, WebPdfResult};
use super::fonts::{FontManager, TextBrush};
use krilla::geom::Point;
use krilla::surface::Surface;
use krilla::paint::Fill;
use krilla::color::rgb;
use krilla::num::NormalizedF32;
use krilla::text::{Font as KrillaFont, GlyphId, KrillaGlyph};
use parley::layout::GlyphRun;
use std::sync::Arc;

/// Glyph renderer for converting Parley glyph runs to Krilla rendering
pub struct GlyphRenderer {
    /// Font manager for font caching and conversion
    font_manager: FontManager,
}

/// Glyph run rendering configuration
#[derive(Debug, Clone)]
pub struct GlyphRenderConfig {
    /// Whether to use subpixel positioning
    pub subpixel_positioning: bool,
    /// Whether to apply font hinting
    pub use_hinting: bool,
    /// Text direction for proper glyph ordering
    pub text_direction: TextDirection,
}

/// Text direction for bidirectional text support
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextDirection {
    LeftToRight,
    RightToLeft,
    TopToBottom,
}

impl Default for GlyphRenderConfig {
    fn default() -> Self {
        Self {
            subpixel_positioning: true,
            use_hinting: true,
            text_direction: TextDirection::LeftToRight,
        }
    }
}

impl GlyphRenderer {
    /// Create a new glyph renderer
    pub fn new() -> Self {
        Self {
            font_manager: FontManager::new(),
        }
    }

    /// Create a new glyph renderer with existing font manager
    pub fn with_font_manager(font_manager: FontManager) -> Self {
        Self { font_manager }
    }

    /// Render a Parley glyph run to Krilla surface
    pub fn render_glyph_run(
        &mut self,
        surface: &mut Surface,
        glyph_run: &GlyphRun<'_, TextBrush>,
        base_position: Point,
        text_content: &str,
        config: &GlyphRenderConfig,
    ) -> WebPdfResult<()> {
        // Skip empty text to prevent Krilla panic
        if text_content.trim().is_empty() {
            return Ok(());
        }

        // Get run properties
        let run_x = base_position.x + glyph_run.offset();
        let run_y = base_position.y + glyph_run.baseline();

        // Get font and styling from run
        let run = glyph_run.run();
        let font = run.font();
        let font_size = run.font_size();

        // Get or create Krilla font
        // Convert font data to the correct type for Krilla
        let font_data = font.data.as_ref().as_ref().to_vec();
        let font_data_arc: Arc<[u8]> = Arc::from(font_data);
        let krilla_font = self.font_manager.get_krilla_font(font_data_arc, font.index, 0)?;

        // Collect glyphs with proper positioning
        let glyphs = self.collect_glyphs(glyph_run, font_size, text_content, config)?;

        // Get text color from brush - use default color for now
        // TODO: Extract actual color from parley::Style<TextBrush>
        let krilla_color = rgb::Color::new(0, 0, 0); // Default black

        // Render glyphs to surface
        self.render_glyphs_to_surface(
            surface,
            &glyphs,
            &krilla_font,
            Point { x: run_x, y: run_y },
            krilla_color,
            text_content,
            font_size,
            config,
        )?;

        Ok(())
    }

    /// Collect glyphs from a Parley glyph run
    fn collect_glyphs(
        &self,
        glyph_run: &GlyphRun<'_, TextBrush>,
        font_size: f32,
        text_content: &str,
        config: &GlyphRenderConfig,
    ) -> WebPdfResult<Vec<KrillaGlyph>> {
        let mut glyphs = Vec::new();
        let mut x_offset = 0.0;

        for glyph in glyph_run.glyphs() {
            // Calculate normalized positions
            let x_pos = if config.subpixel_positioning {
                glyph.x / font_size
            } else {
                (glyph.x / font_size).round()
            };

            let y_pos = if config.subpixel_positioning {
                glyph.y / font_size
            } else {
                (glyph.y / font_size).round()
            };

            let advance = glyph.advance / font_size;

            // Create Krilla glyph
            let krilla_glyph = KrillaGlyph::new(
                GlyphId::new(glyph.id as u32),
                advance,
                x_pos,
                y_pos,
                0.0, // Rotation (not currently used)
                0..text_content.len(), // Text range
                None, // Cluster (not currently used)
            );

            glyphs.push(krilla_glyph);
            x_offset += glyph.advance;
        }

        // Apply text direction adjustments if needed
        if config.text_direction == TextDirection::RightToLeft {
            glyphs.reverse();
        }

        Ok(glyphs)
    }

    /// Render glyphs to Krilla surface
    fn render_glyphs_to_surface(
        &self,
        surface: &mut Surface,
        glyphs: &[KrillaGlyph],
        krilla_font: &Arc<KrillaFont>,
        position: Point,
        color: rgb::Color,
        text_content: &str,
        font_size: f32,
        config: &GlyphRenderConfig,
    ) -> WebPdfResult<()> {
        // Set fill color
        surface.set_fill(Some(Fill {
            paint: color.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));

        // Draw glyphs
        surface.draw_glyphs(
            position,
            glyphs,
            (**krilla_font).clone(),
            text_content,
            font_size,
            config.use_hinting,
        );

        Ok(())
    }

    /// Render text with automatic glyph run processing
    pub fn render_text_layout(
        &mut self,
        surface: &mut Surface,
        layout: &parley::Layout<TextBrush>,
        base_position: Point,
        text_content: &str,
        config: &GlyphRenderConfig,
    ) -> WebPdfResult<()> {
        for line in layout.lines() {
            for item in line.items() {
                match item {
                    parley::layout::PositionedLayoutItem::GlyphRun(glyph_run) => {
                        self.render_glyph_run(surface, &glyph_run, base_position, text_content, config)?;
                    }
                    parley::layout::PositionedLayoutItem::InlineBox(_inline_box) => {
                        // Handle inline boxes if needed in the future
                        // This could include images, special characters, etc.
                    }
                }
            }
        }
        Ok(())
    }

    /// Get mutable reference to font manager
    pub fn font_manager_mut(&mut self) -> &mut FontManager {
        &mut self.font_manager
    }

    /// Get reference to font manager
    pub fn font_manager(&self) -> &FontManager {
        &self.font_manager
    }

    /// Calculate glyph metrics for layout purposes
    pub fn calculate_glyph_metrics(
        &mut self,
        glyph_run: &GlyphRun<'_, TextBrush>,
    ) -> WebPdfResult<GlyphMetrics> {
        let run = glyph_run.run();
        let font_size = run.font_size();
        
        let mut total_advance = 0.0;
        let mut min_x = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;

        for glyph in glyph_run.glyphs() {
            total_advance += glyph.advance;
            min_x = min_x.min(glyph.x);
            max_x = max_x.max(glyph.x + glyph.advance);
            min_y = min_y.min(glyph.y);
            max_y = max_y.max(glyph.y);
        }

        Ok(GlyphMetrics {
            width: total_advance,
            height: font_size,
            baseline: glyph_run.baseline(),
            ascent: max_y,
            descent: min_y,
            bounds: GlyphBounds {
                min_x,
                max_x,
                min_y,
                max_y,
            },
        })
    }
}

impl Default for GlyphRenderer {
    fn default() -> Self {
        Self::new()
    }
}

/// Glyph metrics for layout calculations
#[derive(Debug, Clone)]
pub struct GlyphMetrics {
    /// Total width of the glyph run
    pub width: f32,
    /// Height of the glyph run
    pub height: f32,
    /// Baseline position
    pub baseline: f32,
    /// Ascent above baseline
    pub ascent: f32,
    /// Descent below baseline
    pub descent: f32,
    /// Tight bounding box
    pub bounds: GlyphBounds,
}

/// Glyph bounding box
#[derive(Debug, Clone)]
pub struct GlyphBounds {
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
}

impl GlyphBounds {
    /// Get the width of the bounds
    pub fn width(&self) -> f32 {
        self.max_x - self.min_x
    }

    /// Get the height of the bounds
    pub fn height(&self) -> f32 {
        self.max_y - self.min_y
    }
}

/// Create a glyph render config optimized for PDF output
pub fn create_pdf_glyph_config() -> GlyphRenderConfig {
    GlyphRenderConfig {
        subpixel_positioning: false, // PDF works better with pixel-aligned glyphs
        use_hinting: true,          // Enable hinting for better readability
        text_direction: TextDirection::LeftToRight,
    }
}

/// Create a glyph render config optimized for high-quality text
pub fn create_high_quality_glyph_config() -> GlyphRenderConfig {
    GlyphRenderConfig {
        subpixel_positioning: true, // Enable subpixel positioning for smooth text
        use_hinting: true,
        text_direction: TextDirection::LeftToRight,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_glyph_renderer_creation() {
        let renderer = GlyphRenderer::new();
        assert!(true); // Just test that it creates without panic
    }

    #[test]
    fn test_glyph_config_defaults() {
        let config = GlyphRenderConfig::default();
        assert!(config.subpixel_positioning);
        assert!(config.use_hinting);
        assert_eq!(config.text_direction, TextDirection::LeftToRight);
    }

    #[test]
    fn test_pdf_glyph_config() {
        let config = create_pdf_glyph_config();
        assert!(!config.subpixel_positioning); // PDF should use pixel alignment
        assert!(config.use_hinting);
    }

    #[test]
    fn test_glyph_bounds() {
        let bounds = GlyphBounds {
            min_x: 10.0,
            max_x: 50.0,
            min_y: -5.0,
            max_y: 20.0,
        };
        assert_eq!(bounds.width(), 40.0);
        assert_eq!(bounds.height(), 25.0);
    }
}