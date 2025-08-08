//! # PDF Renderer Core
//!
//! This module implements the core PDF generation functionality using Krilla.
//! It migrates functionality from the prototype PDF renderer with enhanced architecture.

use super::{
    BackendCapabilities, DocumentMetadata, DocumentSettings, FontSet, PageSize, PdfDocument,
    PdfPage, RenderBackend,
};

// Placeholder types until properly implemented
pub type BackgroundImage = String;
pub type BorderSegment = String;
pub type CornerRadii = f32;
use crate::layout::{LayoutNodeContext, LayoutNodeType, LayoutTree};
use crate::style::{ComputedStyle, ComputedStyleSet, PropertyValue};
use crate::utils::{config::RenderConfig, WebPdfError, WebPdfResult};
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::num::NormalizedF32;
use krilla::paint::{Fill, FillRule, LinearGradient, SpreadMethod, Stop};
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph, TextDirection};
use krilla::Data;
use krilla::{page::PageSettings, Document};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use taffy::{Layout, NodeId, Size as TaffySize};

/// Krilla-based PDF rendering backend
pub struct KrillaBackend {
    /// Configuration for rendering
    config: RenderConfig,
    /// Font cache for reusing loaded font data (raw bytes)
    font_cache: Arc<Mutex<HashMap<String, Arc<[u8]>>>>,
    /// Current document being rendered
    current_document: Option<Document>,
    /// Backend capabilities
    capabilities: BackendCapabilities,
}

impl std::fmt::Debug for KrillaBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KrillaBackend")
            .field("config", &self.config)
            .field("capabilities", &self.capabilities)
            .field("has_document", &self.current_document.is_some())
            .finish()
    }
}

/// Document structure adapter for Krilla
pub struct KrillaDocument {
    /// Krilla document instance
    pub document: Document,
    /// Document pages information
    pub pages: Vec<KrillaPageInfo>,
    /// Document metadata
    pub metadata: DocumentMetadata,
}

impl std::fmt::Debug for KrillaDocument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KrillaDocument")
            .field("pages", &self.pages)
            .field("metadata", &self.metadata)
            .finish()
    }
}

/// Page information for Krilla backend
#[derive(Debug)]
pub struct KrillaPageInfo {
    /// Page dimensions
    pub size: PageSize,
    /// Page number
    pub page_number: usize,
    /// Content bounds
    pub content_bounds: Rect,
}

/// Node rendering context for layout traversal
#[derive(Debug)]
struct NodeRenderContext {
    /// Absolute position from layout
    position: Point,
    /// Node size from layout
    size: TaffySize<f32>,
    /// Computed style for this node
    style: Option<ComputedStyle>,
    /// Parent context for inheritance
    parent_context: Option<Box<NodeRenderContext>>,
}

impl KrillaBackend {
    /// Create new Krilla backend
    pub fn new(config: RenderConfig) -> WebPdfResult<Self> {
        let capabilities = BackendCapabilities {
            vector_graphics: true,
            font_embedding: true,
            transparency: true,
            gradients: true,
            clipping: true,
            max_page_size: PageSize::new(14400.0, 14400.0), // 200 inches at 72 DPI
        };

        Ok(Self {
            config,
            font_cache: Arc::new(Mutex::new(HashMap::new())),
            current_document: None,
            capabilities,
        })
    }

    /// Render node recursively using layout tree
    fn render_node_recursive(
        &mut self,
        surface: &mut Surface<'_>,
        layout_tree: &LayoutTree,
        node_id: NodeId,
        styles: &ComputedStyleSet,
        parent_offset: Point,
    ) -> WebPdfResult<()> {
        // Get layout information
        // Get layout directly from the layout tree engine
        let layout = layout_tree.engine.layout(node_id)
            .map_err(|e| WebPdfError::RenderError {
                message: format!("Failed to get layout for node: {}", e),
            })?;

        // Try to find element_id for this node_id (optional, for context)
        let element_id = layout_tree
            .node_map
            .iter()
            .find(|(_, &mapped_node_id)| mapped_node_id == node_id)
            .map(|(&element_id, _)| element_id)
            .unwrap_or(0); // Use 0 as fallback element ID

        // Calculate absolute position
        let absolute_pos = Point {
            x: parent_offset.x + layout.location.x,
            y: parent_offset.y + layout.location.y,
        };

        // Get node context from layout tree
        // Get node context from the Taffy engine
        let node_context = layout_tree.engine.get_node_context(node_id);

        // Get computed style if available
        let computed_style = if let Some(context) = &node_context {
            styles.get_style(context.element_id).cloned()
        } else {
            None
        };

        // Create render context
        let render_context = NodeRenderContext {
            position: absolute_pos,
            size: layout.size,
            style: computed_style.clone(),
            parent_context: None,
        };

        // Render background and borders first
        if let Some(style) = &computed_style {
            self.render_background(surface, &render_context, style)?;
            self.render_borders(surface, &render_context, style)?;
        }

        // Render content based on node type
        if let Some(context) = &node_context {
            match &context.node_type {
                LayoutNodeType::Text { content, .. } => {
                    if !content.trim().is_empty()
                        && !self.is_in_skipped_context(layout_tree, node_id)
                    {
                        self.render_text_content(
                            surface,
                            &content,
                            &render_context,
                            computed_style.as_ref(),
                        )?;
                    }
                }
                LayoutNodeType::Element { tag_name, .. } => {
                    // Handle special elements if needed
                    if self.should_render_element_content(&tag_name) {
                        // Custom element content rendering could go here
                    }
                }
                _ => {
                    // Other node types don't need special content rendering
                }
            }
        }

        // Render children
        if let Ok(children) = layout_tree.engine.children(node_id) {
            let should_skip_children = if let Some(context) = &node_context {
                match &context.node_type {
                    LayoutNodeType::Element { tag_name, .. } => self.should_skip_element(&tag_name),
                    _ => false,
                }
            } else {
                false
            };

            if !should_skip_children {
                for child_id in children {
                    self.render_node_recursive(
                        surface,
                        layout_tree,
                        child_id,
                        styles,
                        absolute_pos,
                    )?;
                }
            }
        }

        Ok(())
    }

    /// Render background for a node
    fn render_background(
        &self,
        surface: &mut Surface<'_>,
        context: &NodeRenderContext,
        style: &ComputedStyle,
    ) -> WebPdfResult<()> {
        // Check for background-color property
        if let Some(PropertyValue::Color(color)) = style.properties.get("background-color") {
            let krilla_color = rgb::Color::new(color.r, color.g, color.b);

            // Create background rectangle
            if let Some(rect) = Rect::from_xywh(
                context.position.x,
                context.position.y,
                context.size.width,
                context.size.height,
            ) {
                let mut path_builder = PathBuilder::new();
                path_builder.push_rect(rect);

                if let Some(path) = path_builder.finish() {
                    surface.set_fill(Some(Fill {
                        paint: krilla_color.into(),
                        opacity: NormalizedF32::new(color.alpha).unwrap_or(NormalizedF32::ONE),
                        rule: FillRule::NonZero,
                    }));
                    surface.draw_path(&path);
                }
            }
        }

        // Handle background gradients
        // TODO: Implement gradient background rendering when Gradient type is available
        // if let Some(PropertyValue::Gradient(gradient)) = style.properties.get("background-image") {
        //     self.render_background_gradient(surface, context, gradient)?;
        // TODO: Implement gradient background rendering when Gradient type is available
        // /// Render background gradient
        // fn render_background_gradient(
        //     &self,
        //     surface: &mut Surface<'_>,fix src/render/text/measurement.rs and src/render/text/mod.rs
        //     context: &NodeRenderContext,
        //     gradient: &crate::style::Gradient,
        // ) -> WebPdfResult<()> {
        //     let linear_gradient = LinearGradient {
        //         x1: context.position.x,
        //         y1: context.position.y,
        //         x2: context.position.x + context.size.width,
        //         y2: context.position.y,
        //         transform: Default::default(),
        //         spread_method: SpreadMethod::Pad,
        //         stops: gradient
        //             .stops
        //             .iter()
        //             .map(|stop| Stop {
        //                 offset: NormalizedF32::new(stop.position).unwrap_or(NormalizedF32::ZERO),
        //                 color: rgb::Color::new(stop.color.r, stop.color.g, stop.color.b).into(),
        //                 opacity: NormalizedF32::new(stop.color.a as f32 / 255.0)
        //                     .unwrap_or(NormalizedF32::ONE),
        //             })
        //             .collect(),
        //         anti_alias: true,
        //     };
        //
        //     if let Some(rect) = Rect::from_xywh(
        //         context.position.x,
        //         context.position.y,
        //         context.size.width,
        //         context.size.height,
        //     ) {
        //         surface.fill_rect(
        //             rect,
        //             &Paint::linear_gradient(linear_gradient),
        //         );
        //     }
        //
        //     Ok(())
        // }
        // TODO: Complete gradient rendering implementation
        Ok(())
    }

    /// Render borders for a node
    fn render_borders(
        &self,
        surface: &mut Surface<'_>,
        context: &NodeRenderContext,
        style: &ComputedStyle,
    ) -> WebPdfResult<()> {
        // Get border properties
        let border_width = self.get_border_width(style);
        let border_color = self.get_border_color(style);
        let border_style = self.get_border_style(style);

        if border_width > 0.0 && border_style != "none" {
            self.render_border_rect(surface, context, border_width, border_color)?;
        }

        Ok(())
    }

    /// Render border rectangle
    fn render_border_rect(
        &self,
        surface: &mut Surface<'_>,
        context: &NodeRenderContext,
        width: f32,
        color: rgb::Color,
    ) -> WebPdfResult<()> {
        let outer_rect = Rect::from_xywh(
            context.position.x,
            context.position.y,
            context.size.width,
            context.size.height,
        );

        let inner_rect = Rect::from_xywh(
            context.position.x + width,
            context.position.y + width,
            context.size.width - 2.0 * width,
            context.size.height - 2.0 * width,
        );

        if let (Some(outer), Some(inner)) = (outer_rect, inner_rect) {
            let mut path_builder = PathBuilder::new();
            path_builder.push_rect(outer);
            path_builder.push_rect(inner);

            if let Some(path) = path_builder.finish() {
                surface.set_fill(Some(Fill {
                    paint: color.into(),
                    opacity: NormalizedF32::ONE,
                    rule: FillRule::EvenOdd,
                }));
                surface.draw_path(&path);
            }
        }

        Ok(())
    }

    /// Render text content
    fn render_text_content(
        &mut self,
        surface: &mut Surface<'_>,
        text: &str,
        context: &NodeRenderContext,
        style: Option<&ComputedStyle>,
    ) -> WebPdfResult<()> {
        if text.trim().is_empty() {
            return Ok(());
        }

        // Extract text properties from style
        let font_size = self.get_font_size(style);
        let font_family = self.get_font_family(style);
        let text_color = self.get_text_color(style);
        let font_weight = self.get_font_weight(style);

        // Load or get cached font
        let font = self.get_or_load_font(&font_family, font_weight)?;

        // Set text color
        surface.set_fill(Some(Fill {
            paint: text_color.into(),
            opacity: NormalizedF32::ONE,
            rule: FillRule::NonZero,
        }));

        // Draw text
        // Calculate proper baseline position
        // The layout engine already accounts for line-height, so we just need a small baseline adjustment
        let baseline_offset = font_size * 0.8; // Standard baseline is about 80% of font height
        
        // Draw text
        surface.draw_text(
            Point {
                x: context.position.x,
                y: context.position.y + baseline_offset, // Proper baseline offset
            },
            font,
            font_size,
            text,
            false, // TODO: Handle text decoration
            TextDirection::Auto,
        );
        Ok(())
    }

    /// Get or load font from cache
    fn get_or_load_font(&mut self, family: &str, weight: i32) -> WebPdfResult<Font> {
        let cache_key = format!("{}-{}", family, weight);

        let mut cache = self.font_cache.lock().unwrap();
        if let Some(font_data) = cache.get(&cache_key) {
            // Create font from cached data
            let font_data_vec = font_data.to_vec();
            let font = Font::new(Data::from(font_data_vec), 0).ok_or_else(|| WebPdfError::RenderError {
                message: "Font creation failed from cached data".to_string(),
            })?;
            return Ok(font);
        }

        // Load system font or use default
        let font_data = self.load_system_font(family, weight)?;
        let font_data_arc: Arc<[u8]> = font_data.into();
        
        // Create font from data
        let font_data_vec = font_data_arc.to_vec();
        let font = Font::new(Data::from(font_data_vec), 0).ok_or_else(|| WebPdfError::RenderError {
            message: "Font loading failed".to_string(),
        })?;

        // Cache the font data (not the Font object)
        cache.insert(cache_key, font_data_arc);
        Ok(font)
    }

    /// Load system font data
    fn load_system_font(&self, family: &str, _weight: i32) -> WebPdfResult<Vec<u8>> {
        // Use embedded fonts from assets directory
        let font_data = match family.to_lowercase().as_str() {
            "noto sans" | "sans-serif" | _ => {
                // Default to NotoSans-Regular for all families for now
                include_bytes!("../../assets/fonts/NotoSans-Regular.ttf")
            }
        };
        Ok(font_data.to_vec())
    }

    /// Utility methods for extracting style properties
    fn get_font_size(&self, style: Option<&ComputedStyle>) -> f32 {
        style
            .and_then(|s| s.properties.get("font-size"))
            .and_then(|v| match v {
                PropertyValue::Length(value, unit) => {
                    // Convert length to pixels based on unit
                    let pixels = match unit {
                        crate::style::computed::LengthUnit::Px => *value,
                        crate::style::computed::LengthUnit::Pt => value * 1.33333, // 1pt = 1.33333px
                        crate::style::computed::LengthUnit::Em => value * 16.0, // Default 1em = 16px
                        crate::style::computed::LengthUnit::Rem => value * 16.0, // Default 1rem = 16px
                        _ => *value, // Fallback to pixel value
                    };
                    Some(pixels)
                }
                _ => None,
            })
            .unwrap_or(16.0)
    }

    fn get_font_family(&self, style: Option<&ComputedStyle>) -> String {
        style
            .and_then(|s| s.properties.get("font-family"))
            .and_then(|v| match v {
                PropertyValue::String(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "Arial".to_string())
    }

    fn get_text_color(&self, style: Option<&ComputedStyle>) -> rgb::Color {
        style
            .and_then(|s| s.properties.get("color"))
            .and_then(|v| match v {
                PropertyValue::Color(c) => Some(rgb::Color::new(c.r, c.g, c.b)),
                _ => None,
            })
            .unwrap_or_else(|| rgb::Color::new(0, 0, 0))
    }

    fn get_font_weight(&self, style: Option<&ComputedStyle>) -> i32 {
        style
            .and_then(|s| s.properties.get("font-weight"))
            .and_then(|v| match v {
                PropertyValue::String(s) => s.parse::<i32>().ok(),
                PropertyValue::String(s) => match s.as_str() {
                    "bold" => Some(700),
                    "normal" => Some(400),
                    _ => None,
                },
                _ => None,
            })
            .unwrap_or(400)
    }

    fn get_border_width(&self, style: &ComputedStyle) -> f32 {
        style
            .properties
            .get("border-width")
            .and_then(|v| match v {
                PropertyValue::Length(len, _unit) => Some(*len), // TODO: Handle unit conversion
                _ => None,
            })
            .unwrap_or(0.0)
    }

    fn get_border_color(&self, style: &ComputedStyle) -> rgb::Color {
        style
            .properties
            .get("border-color")
            .and_then(|v| match v {
                PropertyValue::Color(c) => Some(rgb::Color::new(c.r, c.g, c.b)),
                _ => None,
            })
            .unwrap_or_else(|| rgb::Color::new(0, 0, 0))
    }

    fn get_border_style(&self, style: &ComputedStyle) -> String {
        style
            .properties
            .get("border-style")
            .and_then(|v| match v {
                PropertyValue::String(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "none".to_string())
    }

    /// Check if element should be skipped during rendering
    fn should_skip_element(&self, tag_name: &str) -> bool {
        matches!(
            tag_name,
            "head" | "style" | "script" | "meta" | "title" | "link"
        )
    }

    /// Check if element content should be rendered
    fn should_render_element_content(&self, tag_name: &str) -> bool {
        !matches!(
            tag_name,
            "img"
                | "input"
                | "br"
                | "hr"
                | "area"
                | "base"
                | "col"
                | "embed"
                | "source"
                | "track"
                | "wbr"
        )
    }

    /// Check if node is in a skipped context
    fn is_in_skipped_context(&self, layout_tree: &LayoutTree, node_id: NodeId) -> bool {
        let mut current = node_id;
        while let Some(parent) = layout_tree.engine.parent(current) {
            if let Some(context) = layout_tree.engine.get_node_context(parent) {
                if let LayoutNodeType::Element { tag_name, .. } = &context.node_type {
                    if self.should_skip_element(&tag_name) {
                        return true;
                    }
                }
            }
            current = parent;
        }
        false
    }
}

impl RenderBackend for KrillaBackend {
    fn create_document(&mut self, config: &RenderConfig) -> WebPdfResult<PdfDocument> {
        let krilla_doc = Document::new();
        self.current_document = Some(krilla_doc);

        Ok(PdfDocument {
            pages: Vec::new(),
            metadata: DocumentMetadata::default(),
            fonts: FontSet::default(),
            settings: DocumentSettings::default(),
        })
    }

    fn render_layout_tree(
        &mut self,
        document: &mut PdfDocument,
        layout_tree: &LayoutTree,
        styles: &ComputedStyleSet,
    ) -> WebPdfResult<()> {
        // Get root layout directly from the layout tree engine
        let root_layout = layout_tree.engine.layout(layout_tree.root_node)
            .map_err(|e| WebPdfError::RenderError {
                message: format!("Failed to get root layout: {}", e),
            })?;

        // Find root element_id from root_node (optional, for context)
        let root_element_id = layout_tree
            .node_map
            .iter()
            .find(|(_, &mapped_node_id)| mapped_node_id == layout_tree.root_node)
            .map(|(&element_id, _)| element_id)
            .unwrap_or(0); // Use 0 as fallback root element ID

        let page_width = root_layout.size.width.max(595.0); // A4 width minimum
        let page_height = root_layout.size.height.max(842.0); // A4 height minimum

        // Extract document temporarily to avoid borrowing conflicts
        let mut krilla_doc = self.current_document.take().ok_or_else(|| WebPdfError::RenderError {
            message: "No document created".to_string(),
        })?;

        // Start new page
        let mut page = krilla_doc.start_page_with(PageSettings::new(page_width, page_height));
        let mut surface = page.surface();

        // Render the layout tree recursively
        self.render_node_recursive(
            &mut surface,
            layout_tree,
            layout_tree.root_node,
            styles,
            Point { x: 0.0, y: 0.0 },
        )?;

        // Finish the page
        surface.finish();
        page.finish();

        // Put the document back
        self.current_document = Some(krilla_doc);

        // Update document pages info
        document.pages.push(PdfPage {
            size: PageSize::new(page_width, page_height),
            content: Vec::new(), // Content is handled by Krilla
            settings: super::PageSettings::default(),
        });

        Ok(())
    }

    fn finalize_document(&mut self, _document: PdfDocument) -> WebPdfResult<Vec<u8>> {
        let krilla_doc = self
            .current_document
            .take()
            .ok_or_else(|| WebPdfError::RenderError {
                message: "No document to finalize".to_string(),
            })?;

        let pdf_bytes = krilla_doc.finish().map_err(|e| WebPdfError::RenderError {
            message: format!("PDF finalization error: {:?}", e),
        })?;

        Ok(pdf_bytes)
    }

    fn capabilities(&self) -> BackendCapabilities {
        self.capabilities.clone()
    }

    fn backend_name(&self) -> &'static str {
        "Krilla"
    }
}

// Placeholder types for missing style system types
mod placeholder_types {
    #[derive(Debug, Clone)]
    pub struct Gradient {
        pub stops: Vec<GradientStop>,
    }

    #[derive(Debug, Clone)]
    pub struct GradientStop {
        pub position: f32,
        pub color: Color,
    }

    #[derive(Debug, Clone)]
    pub struct Color {
        pub r: u8,
        pub g: u8,
        pub b: u8,
        pub a: u8,
    }

    #[derive(Debug, Clone)]
    pub struct Length {
        pub value: f32,
        pub unit: LengthUnit,
    }

    #[derive(Debug, Clone)]
    pub enum LengthUnit {
        Px,
        Em,
        Rem,
        Percent,
    }

    impl Length {
        pub fn to_pixels(&self) -> f32 {
            match self.unit {
                LengthUnit::Px => self.value,
                LengthUnit::Em => self.value * 16.0,
                LengthUnit::Rem => self.value * 16.0,
                LengthUnit::Percent => self.value * 16.0 / 100.0,
            }
        }
    }
}

// Placeholder re-exports (will be replaced by actual style system)
pub use placeholder_types::*;

// Supporting types
// Remove duplicate type definitions - they're already imported
