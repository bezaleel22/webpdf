//! Step 6: PDF rendering using Krilla
//!
//! This module traverses the layout tree and renders backgrounds, borders,
//! and text glyphs using Krilla to generate the final PDF output.

use super::style_cascade::ComputedStyles;
use super::taffy_layout::{LayoutTree, NodeContext};
use super::text_measurement::{get_text_measurer, TextBrush};
use krilla::color::rgb;
use krilla::geom::{Point, Rect, PathBuilder};
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::Fill;
use krilla::text::Font;
use krilla::image::Image;
use krilla::text::{GlyphId, KrillaGlyph};
use krilla::surface::Surface;
use krilla::Document;
use parley::{FontContext, LayoutContext};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use parley::layout::PositionedLayoutItem;
use taffy::NodeId;

/// PDF renderer for converting layout trees to PDF documents
pub struct PdfRenderer {
    #[allow(dead_code)]
    font_cx: FontContext,
    #[allow(dead_code)]
    layout_cx: LayoutContext,
    font_cache: HashMap<u64, Font>,
}

impl PdfRenderer {
    /// Create a new PDF renderer instance
    pub fn new() -> Self {
        Self {
            font_cx: FontContext::new(),
            layout_cx: LayoutContext::new(),
            font_cache: HashMap::new(),
        }
    }

    /// Render the layout tree to PDF
    pub fn render_to_pdf(
        &mut self,
        layout_tree: &LayoutTree,
        computed_styles: &[ComputedStyles],
        output_path: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Create PDF document
        let mut document = Document::new();
        
        // Get the root layout to determine page size
        let root_layout = layout_tree.taffy.layout(layout_tree.root_node)?;
        let page_width = root_layout.size.width.max(210.0); // A4 width minimum
        let page_height = root_layout.size.height.max(297.0); // A4 height minimum
        
        // Start page
        let mut page = document.start_page_with(PageSettings::new(page_width, page_height));
        let mut surface = page.surface();

        // Create style lookup map
        // Create style lookup map
        let mut style_map = HashMap::new();
        for computed in computed_styles {
            let key = format!(
                "{}_{:?}_{:?}",
                computed.element_name, computed.element_id, computed.element_classes
            );
            style_map.insert(key, computed);
        }
        // Render the tree recursively
        self.render_node_recursive(
            &mut surface,
            &layout_tree.taffy,
            layout_tree.root_node,
            &style_map,
            Point { x: 0.0, y: 0.0 },
        )?;

        // Finish the page and document
        surface.finish();
        page.finish();
        let pdf_data = document.finish().map_err(|e| format!("PDF generation error: {:?}", e))?;

        // Write to file
        std::fs::write(output_path, &pdf_data)?;
        println!("PDF saved to: {}", output_path);

        Ok(())
    }

    fn render_node_recursive(
        &mut self,
        surface: &mut Surface<'_>,
        taffy: &taffy::TaffyTree<NodeContext>,
        node: NodeId,
        style_map: &HashMap<String, &ComputedStyles>,
        parent_offset: Point,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let layout = taffy.layout(node)?;
        let node_context = taffy.get_node_context(node);

        // Calculate absolute position
        let absolute_pos = Point {
            x: parent_offset.x + layout.location.x,
            y: parent_offset.y + layout.location.y,
        };

        // Get computed styles if available
        let computed_styles = if let Some(NodeContext::Element { tag_name, id, classes }) = node_context {
            // Create the exact key that was used when storing styles
            let style_key = format!("{}_{:?}_{:?}", tag_name, id, classes);
            style_map.get(&style_key).copied()
        } else {
            None
        };

        // Render background
        if let Some(styles) = computed_styles {
            self.render_background(surface, &absolute_pos, &layout.size, styles)?;
        }

        // Render content based on node type
        match node_context {
            Some(NodeContext::Text(text)) => {
                // Only render text if we're not in a skipped context
                if !self.is_in_skipped_context(taffy, node) {
                    // For text nodes, try to get styles from parent element
                    let parent_styles = if let Some(parent) = taffy.parent(node) {
                        if let Some(NodeContext::Element { tag_name: parent_tag, id: parent_id, classes: parent_classes }) = taffy.get_node_context(parent) {
                            let parent_key = format!("{}_{:?}_{:?}", parent_tag, parent_id, parent_classes);
                            style_map.get(&parent_key).copied()
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    
                    self.render_text(surface, text, &absolute_pos, parent_styles)?;
                }
            }
            Some(NodeContext::Element { tag_name: _, .. }) => {
                // Element backgrounds are already rendered above (if not skipped)
                // Borders could be added here
            }
            None => {
                // No specific rendering for context-less nodes
            }
        }

        // Render children (but skip children of non-visual elements)
        if let Ok(children) = taffy.children(node) {
            let should_skip_children = if let Some(NodeContext::Element { tag_name, .. }) = node_context {
                self.should_skip_element(tag_name)
            } else {
                false
            };
            
            if !should_skip_children {
                for child in children {
                    self.render_node_recursive(surface, taffy, child, style_map, absolute_pos)?;
                }
            }
        }

        Ok(())
    }

    fn should_skip_element(&self, tag_name: &str) -> bool {
        matches!(tag_name, "head" | "style" | "script" | "meta" | "title" | "link")
    }
fn is_in_skipped_context(&self, taffy: &taffy::TaffyTree<NodeContext>, node: NodeId) -> bool {
    // Check if any parent is a skipped element
    let mut current = node;
    while let Some(parent) = taffy.parent(current) {
        if let Some(NodeContext::Element { tag_name, .. }) = taffy.get_node_context(parent) {
            if self.should_skip_element(tag_name) {
                return true;
            }
        }
        current = parent;
    }
    false
}

    fn render_background(
        &self,
        surface: &mut Surface<'_>,
        position: &Point,
        size: &taffy::Size<f32>,
        styles: &ComputedStyles,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Check for background color
        if let Some(bg_color) = styles.styles.get("background-color") {
            let color = parse_color(bg_color).unwrap_or(rgb::Color::new(255, 255, 255));
            
            // Create rectangle path for background
            if let Some(rect) = Rect::from_xywh(position.x, position.y, size.width, size.height) {
                let mut path_builder = PathBuilder::new();
                path_builder.push_rect(rect);
                if let Some(path) = path_builder.finish() {
                    // Set fill and draw the background rectangle
                    surface.set_fill(Some(Fill {
                        paint: color.into(),
                        opacity: NormalizedF32::ONE,
                        rule: Default::default(),
                    }));
                    surface.draw_path(&path);
                }
            }
        }

        Ok(())
    }

    fn render_text(
        &mut self,
        surface: &mut Surface<'_>,
        text: &str,
        position: &Point,
        computed_styles: Option<&ComputedStyles>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Extract styling from computed styles or use defaults
        let font_size = if let Some(styles) = computed_styles {
            styles.styles.get("font-size")
                .and_then(|fs| parse_font_size(fs))
                .unwrap_or(16.0)
        } else {
            16.0
        };
        
        let font_family = if let Some(styles) = computed_styles {
            styles.styles.get("font-family")
                .map(|f| parse_font_family(f))
                .unwrap_or_else(|| "system-ui".to_string())
        } else {
            "system-ui".to_string()
        };

        let font_weight = if let Some(styles) = computed_styles {
            if styles.styles.get("font-weight").map_or(false, |w| w == "bold") {
                Some(600.0)
            } else {
                None
            }
        } else {
            None
        };

        let text_color_rgba = if let Some(styles) = computed_styles {
            if let Some(color_str) = styles.styles.get("color") {
                // Parse simple color names or hex values
                match color_str.as_str() {
                    "red" => [255, 0, 0, 255],
                    "blue" => [0, 0, 255, 255],
                    "green" => [0, 128, 0, 255],
                    "white" => [255, 255, 255, 255],
                    _ => [0, 0, 0, 255], // Default black
                }
            } else {
                [0, 0, 0, 255]
            }
        } else {
            [0, 0, 0, 255]
        };

        // Check for bold/italic from element context
        let is_bold = computed_styles.map_or(false, |s| s.element_name == "strong" || s.element_name == "b");
        let is_italic = computed_styles.map_or(false, |s| s.element_name == "em" || s.element_name == "i");

        // Get the text measurer to create a proper layout
        let measurer_mutex = get_text_measurer();
        let mut measurer = measurer_mutex.lock().unwrap();
        
        // Skip empty text to prevent Krilla panic
        if text.trim().is_empty() {
            return Ok(());
        }

        // Create a proper Parley layout with full styling
        let layout = measurer.create_layout(
            text,
            None, // No width constraint for now
            font_size,
            &font_family,
            font_weight,
            Some(text_color_rgba),
            is_bold,
            is_italic,
        );

        // Convert RGBA to Krilla color
        let krilla_color = rgb::Color::new(text_color_rgba[0], text_color_rgba[1], text_color_rgba[2]);

        // Render the layout using the improved approach from the example
        for line in layout.lines() {
            let _line_y = position.y + line.metrics().baseline;
            
            for item in line.items() {
                match item {
                    PositionedLayoutItem::GlyphRun(glyph_run) => {
                        self.render_glyph_run(surface, &glyph_run, position, krilla_color, text)?;
                    }
                    PositionedLayoutItem::InlineBox(_inline_box) => {
                        // Handle inline boxes if needed in the future
                    }
                }
            }
        }

        Ok(())
    }

    fn render_glyph_run(
        &mut self,
        surface: &mut Surface<'_>,
        glyph_run: &parley::layout::GlyphRun<'_, TextBrush>,
        base_position: &Point,
        text_color: rgb::Color,
        text_content: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Skip empty text to prevent Krilla panic
        if text_content.trim().is_empty() {
            return Ok(());
        }
        // Get run properties
        let mut _run_x = base_position.x + glyph_run.offset();
        let run_y = base_position.y + glyph_run.baseline();
        
        // Get the run from the glyph run
        let run = glyph_run.run();
        let font = run.font();
        let font_size = run.font_size();
        
        // Get or create Krilla font
        let (font_data, font_id) = font.data.clone().into_raw_parts();
        let krilla_font = self.font_cache
            .entry(font_id)
            .or_insert_with(|| Font::new(font_data.into(), font.index).unwrap());

        // Collect and render glyphs
        let mut glyphs = Vec::new();
        for glyph in glyph_run.glyphs() {
            glyphs.push(KrillaGlyph::new(
                GlyphId::new(glyph.id as u32),
                glyph.advance / font_size,
                glyph.x / font_size,
                glyph.y / font_size,
                0.0,
                0..text_content.len(), // Use full text range
                None,
            ));
            _run_x += glyph.advance;
        }

        // Set text color and draw
        surface.set_fill(Some(Fill {
            paint: text_color.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));

        surface.draw_glyphs(
            Point { x: base_position.x + glyph_run.offset(), y: run_y },
            &glyphs,
            krilla_font.clone(),
            text_content, // Use actual text content
            font_size,
            false,
        );

        Ok(())
    }
}

/// Parse font size from CSS value (supports px, pt, em, rem, %)
fn parse_font_size(font_size_str: &str) -> Option<f32> {
    let trimmed = font_size_str.trim().to_lowercase();
    
    if let Some(px_pos) = trimmed.find("px") {
        trimmed[..px_pos].parse::<f32>().ok()
    } else if let Some(pt_pos) = trimmed.find("pt") {
        // Convert points to pixels (1pt = 1.33px approximately)
        trimmed[..pt_pos].parse::<f32>().ok().map(|pt| pt * 1.33)
    } else if let Some(em_pos) = trimmed.find("em") {
        // Convert em to pixels (assuming 1em = 16px base)
        trimmed[..em_pos].parse::<f32>().ok().map(|em| em * 16.0)
    } else if let Some(rem_pos) = trimmed.find("rem") {
        // Convert rem to pixels (assuming 1rem = 16px base)
        trimmed[..rem_pos].parse::<f32>().ok().map(|rem| rem * 16.0)
    } else if let Some(percent_pos) = trimmed.find("%") {
        // Convert percentage to pixels (assuming 100% = 16px base)
        trimmed[..percent_pos].parse::<f32>().ok().map(|percent| (percent / 100.0) * 16.0)
    } else {
        // Try to parse as plain number (assume pixels)
        trimmed.parse::<f32>().ok()
    }
}

/// Parse font family from CSS value (handles quotes, fallbacks, etc.)
fn parse_font_family(font_family_str: &str) -> String {
    let cleaned = font_family_str
        .trim()
        .replace("\"", "")
        .replace("'", "");
    
    // Take the first font family from comma-separated list
    if let Some(first_font) = cleaned.split(',').next() {
        let font = first_font.trim();
        
        // Map common CSS font families to system fonts
        match font.to_lowercase().as_str() {
            "serif" | "times" | "times new roman" => "Times New Roman".to_string(),
            "sans-serif" | "arial" | "helvetica" => "Arial".to_string(),
            "monospace" | "courier" | "courier new" => "Courier New".to_string(),
            "system-ui" | "-apple-system" | "blinkmacsystemfont" => "system-ui".to_string(),
            _ => font.to_string(),
        }
    } else {
        "system-ui".to_string()
    }
}

/// Parse CSS color string to RGB color
fn parse_color(color_str: &str) -> Option<rgb::Color> {
    match color_str.trim().to_lowercase().as_str() {
        "yellow" => Some(rgb::Color::new(255, 255, 0)),
        "red" => Some(rgb::Color::new(255, 0, 0)),
        "green" => Some(rgb::Color::new(0, 255, 0)),
        "blue" => Some(rgb::Color::new(0, 0, 255)),
        "black" => Some(rgb::Color::new(0, 0, 0)),
        "white" => Some(rgb::Color::new(255, 255, 255)),
        _ => {
            // Try to parse hex colors like #RRGGBB
            if color_str.starts_with('#') && color_str.len() == 7 {
                let r = u8::from_str_radix(&color_str[1..3], 16).ok()?;
                let g = u8::from_str_radix(&color_str[3..5], 16).ok()?;
                let b = u8::from_str_radix(&color_str[5..7], 16).ok()?;
                Some(rgb::Color::new(r, g, b))
            } else {
                None
            }
        }
    }
}

/// Create a global PDF renderer instance
static PDF_RENDERER: OnceLock<Mutex<PdfRenderer>> = OnceLock::new();

/// Get or create the global PDF renderer
pub fn get_pdf_renderer() -> &'static Mutex<PdfRenderer> {
    PDF_RENDERER.get_or_init(|| Mutex::new(PdfRenderer::new()))
}

/// Main function to render layout tree to PDF
pub fn render_layout_to_pdf(
    layout_tree: &LayoutTree,
    computed_styles: &[ComputedStyles],
    output_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let renderer_mutex = get_pdf_renderer();
    let mut renderer = renderer_mutex.lock().unwrap();
    renderer.render_to_pdf(layout_tree, computed_styles, output_path)
}

/// Render layout tree to PDF bytes (for the new engine API)
pub fn render_layout_to_pdf_bytes(
    layout_tree: &LayoutTree,
    computed_styles: &[ComputedStyles],
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    // Create a temporary file to work with the existing renderer
    let temp_file = std::env::temp_dir().join("temp_pdf_output.pdf");
    
    // Use existing function to write to temp file
    render_layout_to_pdf(layout_tree, computed_styles, temp_file.to_str().unwrap())?;
    
    // Read the bytes and return them
    let pdf_bytes = std::fs::read(&temp_file)?;
    
    // Clean up temp file
    let _ = std::fs::remove_file(&temp_file);
    
    Ok(pdf_bytes)
}