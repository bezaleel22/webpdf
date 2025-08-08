//! # Layout Engine Implementation
//!
//! This module provides the core layout computation engine using Taffy integration.
//! It handles CSS layout algorithms including flexbox, grid, and block layout.

use super::{LayoutTree, LayoutResult, LayoutContext, LayoutMetrics, Viewport};
use super::box_model::BoxModelCalculator;
use crate::parser::ParsedDocument;
use crate::style::{ComputedStyleSet, ComputedStyle, ElementId, PropertyValue};
use crate::style::computed::LengthUnit;
use crate::utils::{WebPdfError, WebPdfResult, config::LayoutConfig};
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use std::collections::HashMap;
use std::cell::RefCell;
use taffy::prelude::*;

/// Layout node context containing element information
#[derive(Debug, Clone)]
pub struct LayoutNodeContext {
    /// Element ID from the DOM
    pub element_id: ElementId,
    /// Type of layout node
    pub node_type: LayoutNodeType,
    /// Computed style for this node
    pub computed_style: ComputedStyle,
    /// Original DOM handle reference
    pub dom_handle: Option<String>, // Simplified reference
}

/// Type of layout node
#[derive(Debug, Clone, PartialEq)]
pub enum LayoutNodeType {
    /// DOM element node
    Element { 
        tag_name: String,
        attributes: HashMap<String, String>,
    },
    /// Text content node
    Text { 
        content: String,
        trimmed: String,
    },
    /// Generated pseudo-element
    Generated {
        pseudo_type: PseudoElementType,
    },
    /// Document root
    Document,
}

/// Pseudo-element types
#[derive(Debug, Clone, PartialEq)]
pub enum PseudoElementType {
    Before,
    After,
    FirstLine,
    FirstLetter,
}

/// Main layout computation engine
pub struct LayoutEngine {
    /// Layout configuration
    config: LayoutConfig,
    /// Text measurement integration
    text_measurer: super::TextMeasurer,
    /// Box model calculator
    box_model_calculator: BoxModelCalculator,
    /// Performance metrics
    metrics: LayoutMetrics,
    /// Node creation counter for unique IDs
    node_counter: usize,
}

impl std::fmt::Debug for LayoutEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LayoutEngine")
            .field("config", &self.config)
            .field("metrics", &self.metrics)
            .field("node_counter", &self.node_counter)
            .finish()
    }
}

impl LayoutEngine {
    /// Create a new layout engine
    pub fn new(config: LayoutConfig) -> Self {
        Self {
            text_measurer: super::TextMeasurer::new(config.clone()),
            box_model_calculator: BoxModelCalculator::new(),
            config,
            metrics: LayoutMetrics::default(),
            node_counter: 0,
        }
    }

    /// Build layout tree from document and computed styles
    pub fn build_layout_tree(
        &mut self,
        document: &ParsedDocument,
        computed_styles: &ComputedStyleSet,
    ) -> WebPdfResult<LayoutTree> {
        let start_time = std::time::Instant::now();
        
        let mut layout_tree = LayoutTree::new(self.config.clone());
        let context = LayoutContext::new(
            Viewport::new(self.config.viewport_width, self.config.viewport_height),
            self.config.clone(),
        );
        
        // Build the layout tree recursively from the document root
        let root_node = self.build_node_recursive(
            &document.dom.document,
            computed_styles,
            &mut layout_tree,
            &context,
            0,
            false,
        )?;
        
        layout_tree.root_node = root_node;
        
        // Update metrics
        let elapsed = start_time.elapsed().as_millis() as u64;
        self.metrics.computation_time_ms += elapsed;
        self.metrics.computations_performed += 1;
        
        layout_tree.metrics = self.metrics.clone();
        
        Ok(layout_tree)
    }

    /// Compute layout for the entire tree
    pub fn compute_layout(
        &mut self,
        layout_tree: &mut LayoutTree,
        viewport: Viewport,
    ) -> WebPdfResult<()> {
        let start_time = std::time::Instant::now();
        
        // Define available space
        let available_space = Size {
            width: AvailableSpace::Definite(viewport.width),
            height: AvailableSpace::Definite(viewport.height),
        };
        
        // Compute layout with text measurement
        layout_tree.engine.compute_layout_with_measure(
            layout_tree.root_node,
            available_space,
            |known_dimensions, available_space, node_id, node_context, style| {
                self.measure_function(known_dimensions, available_space, node_id, node_context, style)
            },
        ).map_err(|e| WebPdfError::LayoutError {
            message: format!("Failed to compute layout: {}", e),
        })?;
        
        // Cache layout results
        self.cache_layout_results(layout_tree)?;
        
        // Update metrics
        let elapsed = start_time.elapsed().as_millis() as u64;
        self.metrics.computation_time_ms += elapsed;
        layout_tree.metrics = self.metrics.clone();
        
        Ok(())
    }

    /// Get layout engine metrics
    pub fn metrics(&self) -> &LayoutMetrics {
        &self.metrics
    }

    /// Reset layout engine metrics
    pub fn reset_metrics(&mut self) {
        self.metrics = LayoutMetrics::default();
    }

    // Private helper methods

    fn build_node_recursive(
        &mut self,
        handle: &Handle,
        computed_styles: &ComputedStyleSet,
        layout_tree: &mut LayoutTree,
        context: &LayoutContext,
        depth: usize,
        in_skipped_context: bool,
    ) -> WebPdfResult<NodeId> {
        match &handle.data {
            NodeData::Element { name, attrs, .. } => {
                let element_name = name.local.as_ref();
                self.build_element_node(
                    handle, element_name, attrs, computed_styles, layout_tree, context, depth, in_skipped_context
                )
            }
            NodeData::Text { contents } => {
                self.build_text_node(
                    contents, layout_tree, context, in_skipped_context
                )
            }
            NodeData::Document => {
                self.build_document_node(
                    handle, computed_styles, layout_tree, context, depth
                )
            }
            _ => {
                // Other node types (comments, etc.) - create minimal hidden nodes
                self.build_minimal_node(layout_tree)
            }
        }
    }

    fn build_element_node(
        &mut self,
        handle: &Handle,
        name: &str, // Now using actual element name
        _attrs: &RefCell<Vec<html5ever::Attribute>>, // Using RefCell from imports
        computed_styles: &ComputedStyleSet,
        layout_tree: &mut LayoutTree,
        context: &LayoutContext,
        depth: usize,
        in_skipped_context: bool,
    ) -> WebPdfResult<NodeId> {
        // Use actual element name
        let element_name = name.to_string();
        let is_skipped = self.should_skip_element(&element_name);
        let child_in_skipped_context = in_skipped_context || is_skipped;
        
        // Extract attributes - simplified
        let attributes = HashMap::new(); // Would call self.extract_attributes(attrs) in real implementation
        let element_id = self.generate_element_id(&element_name, &attributes, depth);
        
        // Get computed style
        let default_style = self.default_computed_style();
        let computed_style = computed_styles.get_style(element_id)
            .unwrap_or(&default_style);
        
        // Convert to Taffy style
        let taffy_style = convert_computed_style_to_taffy(&computed_style);
        
        // Build children first
        let mut children = Vec::new();
        for child in handle.children.borrow().iter() {
            let child_node = self.build_node_recursive(
                child,
                computed_styles,
                layout_tree,
                context,
                depth + 1,
                child_in_skipped_context,
            )?;
            children.push(child_node);
        }
        
        // Create layout node
        let node_context = LayoutNodeContext {
            element_id,
            node_type: LayoutNodeType::Element {
                tag_name: element_name.clone(),
                attributes: attributes.clone(),
            },
            computed_style: computed_style.clone(),
            dom_handle: Some(format!("{}_{}", element_name, depth)),
        };
        
        let node = layout_tree.engine.new_with_children(taffy_style, &children)
            .map_err(|e| WebPdfError::LayoutError {
                message: format!("Failed to create layout node: {}", e),
            })?;
        
        layout_tree.engine.set_node_context(node, Some(node_context))
            .map_err(|e| WebPdfError::LayoutError {
                message: format!("Failed to set node context: {}", e),
            })?;
        
        // Store in node map
        layout_tree.node_map.insert(element_id, node);
        
        Ok(node)
    }

    fn build_text_node(
        &mut self,
        contents: &std::cell::RefCell<html5ever::tendril::StrTendril>,
        layout_tree: &mut LayoutTree,
        _context: &LayoutContext,
        in_skipped_context: bool,
    ) -> WebPdfResult<NodeId> {
        let text_content = contents.borrow().to_string();
        let trimmed = text_content.trim().to_string();
        
        if in_skipped_context || trimmed.is_empty() {
            // Create hidden node for skipped text
            return self.build_minimal_node(layout_tree);
        }
        
        let element_id = self.next_element_id();
        let computed_style = self.default_text_style();
        
        // Text nodes need proper sizing for font metrics
        let font_size = computed_style.get_font_size().unwrap_or(16.0);
        let line_height = computed_style.get_line_height().unwrap_or(1.4);
        let calculated_line_height = font_size * line_height;
        
        // Create style with proper font metrics
        let text_style = Style {
            display: Display::Block,
            size: Size {
                width: auto(), // Let text flow naturally
                height: length(calculated_line_height), // Use calculated line height
            },
            margin: Rect {
                top: length(font_size * 0.05), // Small margin based on font size
                bottom: length(font_size * 0.05),
                left: zero(),
                right: zero(),
            },
            ..Default::default()
        };
        
        let node_context = LayoutNodeContext {
            element_id,
            node_type: LayoutNodeType::Text {
                content: text_content,
                trimmed: trimmed.clone(),
            },
            computed_style,
            dom_handle: None,
        };
        
        let node = layout_tree.engine.new_leaf(text_style)
            .map_err(|e| WebPdfError::LayoutError {
                message: format!("Failed to create text node: {}", e),
            })?;
        
        layout_tree.engine.set_node_context(node, Some(node_context))
            .map_err(|e| WebPdfError::LayoutError {
                message: format!("Failed to set text node context: {}", e),
            })?;
        
        layout_tree.node_map.insert(element_id, node);
        
        Ok(node)
    }

    fn build_document_node(
        &mut self,
        handle: &Handle,
        computed_styles: &ComputedStyleSet,
        layout_tree: &mut LayoutTree,
        context: &LayoutContext,
        depth: usize,
    ) -> WebPdfResult<NodeId> {
        // Build children
        let mut children = Vec::new();
        for child in handle.children.borrow().iter() {
            let child_node = self.build_node_recursive(
                child,
                computed_styles,
                layout_tree,
                context,
                depth + 1,
                false,
            )?;
            children.push(child_node);
        }
        
        let element_id = self.next_element_id();
        
        // Root document style
        let root_style = Style {
            display: Display::Block,
            size: Size {
                width: length(context.viewport.width),
                height: auto(),
            },
            ..Default::default()
        };
        
        let node_context = LayoutNodeContext {
            element_id,
            node_type: LayoutNodeType::Document,
            computed_style: self.default_computed_style(),
            dom_handle: Some("document".to_string()),
        };
        
        let node = layout_tree.engine.new_with_children(root_style, &children)
            .map_err(|e| WebPdfError::LayoutError {
                message: format!("Failed to create document node: {}", e),
            })?;
        
        layout_tree.engine.set_node_context(node, Some(node_context))
            .map_err(|e| WebPdfError::LayoutError {
                message: format!("Failed to set document context: {}", e),
            })?;
        
        layout_tree.node_map.insert(element_id, node);
        
        Ok(node)
    }

    fn build_minimal_node(&mut self, layout_tree: &mut LayoutTree) -> WebPdfResult<NodeId> {
        let minimal_style = Style {
            display: Display::None,
            ..Default::default()
        };
        
        layout_tree.engine.new_leaf(minimal_style)
            .map_err(|e| WebPdfError::LayoutError {
                message: format!("Failed to create minimal node: {}", e),
            })
    }

    fn measure_function(
        &mut self,
        known_dimensions: Size<Option<f32>>,
        available_space: Size<AvailableSpace>,
        _node_id: NodeId,
        node_context: Option<&mut LayoutNodeContext>,
        _style: &Style,
    ) -> Size<f32> {
        if let Some(context) = node_context {
            if let LayoutNodeType::Text { trimmed, .. } = &context.node_type {
                let start_time = std::time::Instant::now();
                
                // Determine constraints
                let max_width = match available_space.width {
                    AvailableSpace::Definite(w) => Some(w),
                    _ => known_dimensions.width,
                };
                
                let result = self.text_measurer.measure_text(
                    trimmed,
                    &context.computed_style,
                    max_width,
                ).unwrap_or_else(|_| Size::ZERO);
                
                // Update metrics
                let elapsed = start_time.elapsed().as_millis() as u64;
                self.metrics.text_measurement_time_ms += elapsed;
                
                return result;
            }
        }
        
        // For non-text nodes, return zero size
        Size::ZERO
    }

    fn cache_layout_results(&mut self, layout_tree: &mut LayoutTree) -> WebPdfResult<()> {
        // Iterate through all nodes and cache their layout results
        for (&element_id, &node_id) in &layout_tree.node_map {
            if let Ok(layout) = layout_tree.engine.layout(node_id) {
                let box_model = self.box_model_calculator.compute_box_model(
                    layout_tree.engine.get_node_context(node_id)
                        .map(|ctx| &ctx.computed_style)
                        .unwrap_or(&self.default_computed_style()),
                    layout.size,
                )?;
                
                let text_layout = if let Some(context) = layout_tree.engine.get_node_context(node_id) {
                    if let LayoutNodeType::Text { trimmed, .. } = &context.node_type {
                        Some(self.text_measurer.create_layout(trimmed, &context.computed_style, Some(layout.size.width))?)
                    } else {
                        None
                    }
                } else {
                    None
                };
                
                let layout_result = LayoutResult {
                    layout: *layout,
                    element_id,
                    box_model,
                    text_layout,
                };
                
                let cache_key = format!("layout_{}", element_id);
                layout_tree.cache.insert(cache_key, layout_result, 1024); // Rough size estimate
            }
        }
        
        Ok(())
    }

    // Helper methods

    fn should_skip_element(&self, tag_name: &str) -> bool {
        matches!(tag_name, "head" | "style" | "script" | "meta" | "title" | "link")
    }

    fn extract_attributes(&self, _attrs: &str) -> HashMap<String, String> {
        // Simplified implementation to avoid private struct access
        // In a real implementation, this would parse the attrs string
        HashMap::new()
    }

    fn generate_element_id(&mut self, tag_name: &str, attributes: &HashMap<String, String>, depth: usize) -> ElementId {
        // Simple ID generation based on tag name, attributes, and depth
        let id_attr = attributes.get("id");
        let class_attr = attributes.get("class");
        
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        use std::hash::{Hash, Hasher};
        
        tag_name.hash(&mut hasher);
        id_attr.hash(&mut hasher);
        class_attr.hash(&mut hasher);
        depth.hash(&mut hasher);
        
        hasher.finish() as ElementId
    }

    fn next_element_id(&mut self) -> ElementId {
        self.node_counter += 1;
        self.node_counter
    }

    fn default_computed_style(&self) -> ComputedStyle {
        ComputedStyle {
            element_id: 0,
            properties: HashMap::new(),
            element_info: crate::style::computed::ElementInfo {
                tag_name: "div".to_string(),
                id: None,
                classes: Vec::new(),
                attributes: HashMap::new(),
            },
            specificity_map: HashMap::new(),
        }
    }

    fn default_text_style(&self) -> ComputedStyle {
        let mut properties = HashMap::new();
        properties.insert("font-size".to_string(), PropertyValue::Length(16.0, LengthUnit::Px));
        properties.insert("font-family".to_string(), PropertyValue::String("serif".to_string()));
        properties.insert("color".to_string(), PropertyValue::String("#000000".to_string()));
        
        ComputedStyle {
            element_id: 0,
            properties,
            element_info: crate::style::computed::ElementInfo {
                tag_name: "text".to_string(),
                id: None,
                classes: Vec::new(),
                attributes: HashMap::new(),
            },
            specificity_map: HashMap::new(),
        }
    }
}

/// Convert computed CSS style to Taffy style
pub fn convert_computed_style_to_taffy(computed_style: &ComputedStyle) -> Style {
    let mut style = Style {
        display: Display::Block,
        flex_direction: FlexDirection::Column,
        ..Default::default()
    };
    
    // Convert CSS properties to Taffy style properties
    for (property, value) in &computed_style.properties {
        match property.as_str() {
            "display" => {
                style.display = match value {
                    PropertyValue::String(val) => match val.as_str() {
                        "block" => Display::Block,
                        "flex" => Display::Flex,
                        "grid" => Display::Grid,
                        "none" => Display::None,
                        _ => Display::Block,
                    },
                    _ => Display::Block,
                };
            }
            "width" => {
                if let Some(width_val) = parse_dimension_value(value) {
                    style.size.width = width_val;
                }
            }
            "height" => {
                if let Some(height_val) = parse_dimension_value(value) {
                    style.size.height = height_val;
                }
            }
            "margin" => {
                if let Some(margin_val) = parse_length_percentage_auto_value(value) {
                    style.margin = Rect {
                        left: margin_val,
                        right: margin_val,
                        top: margin_val,
                        bottom: margin_val,
                    };
                }
            }
            "padding" => {
                if let Some(padding_val) = parse_length_percentage_value(value) {
                    style.padding = Rect {
                        left: padding_val,
                        right: padding_val,
                        top: padding_val,
                        bottom: padding_val,
                    };
                }
            }
            "flex-direction" => {
                style.flex_direction = match value {
                    PropertyValue::String(val) => match val.as_str() {
                        "row" => FlexDirection::Row,
                        "row-reverse" => FlexDirection::RowReverse,
                        "column" => FlexDirection::Column,
                        "column-reverse" => FlexDirection::ColumnReverse,
                        _ => FlexDirection::Row,
                    },
                    _ => FlexDirection::Row,
                };
            }
            "justify-content" => {
                style.justify_content = match value {
                    PropertyValue::String(val) => match val.as_str() {
                        "flex-start" | "start" => Some(JustifyContent::Start),
                        "flex-end" | "end" => Some(JustifyContent::End),
                        "center" => Some(JustifyContent::Center),
                        "space-between" => Some(JustifyContent::SpaceBetween),
                        "space-around" => Some(JustifyContent::SpaceAround),
                        "space-evenly" => Some(JustifyContent::SpaceEvenly),
                        _ => None,
                    },
                    _ => None,
                };
            }
            "align-items" => {
                style.align_items = match value {
                    PropertyValue::String(val) => match val.as_str() {
                        "flex-start" | "start" => Some(AlignItems::Start),
                        "flex-end" | "end" => Some(AlignItems::End),
                        "center" => Some(AlignItems::Center),
                        "stretch" => Some(AlignItems::Stretch),
                        "baseline" => Some(AlignItems::Baseline),
                        _ => None,
                    },
                    _ => None,
                };
            }
            "font-size" => {
                // Store font size for text measurement and line height calculations
                // This will be used during rendering for proper text sizing
                if let PropertyValue::Length(size, LengthUnit::Px) = value {
                    // For text elements, we need to ensure proper height based on font size
                    if style.size.height == auto() {
                        let line_height = computed_style.get_line_height().unwrap_or(1.4);
                        let calculated_height = size * line_height;
                        style.size.height = length(calculated_height);
                    }
                }
            }
            "line-height" => {
                // If line-height is explicitly set and we have font-size, recalculate height
                if let Some(PropertyValue::Length(font_size, LengthUnit::Px)) = computed_style.properties.get("font-size") {
                    if style.size.height == auto() {
                        let line_height = computed_style.get_line_height().unwrap_or(1.4);
                        let calculated_height = font_size * line_height;
                        style.size.height = length(calculated_height);
                    }
                }
            }
            _ => {
                // Other properties not directly supported by Taffy
                // These would be handled during rendering
            }
        }
    }
    
    style
}

// Helper functions for parsing CSS values

fn parse_dimension_value(value: &PropertyValue) -> Option<Dimension> {
    match value {
        PropertyValue::Length(val, unit) => {
            match unit {
                LengthUnit::Px => Some(length(*val)),
                LengthUnit::Percent => Some(percent(*val / 100.0)),
                _ => Some(length(*val)), // Default to pixels
            }
        }
        PropertyValue::String(val) => {
            if val == "auto" {
                Some(auto())
            } else {
                None
            }
        }
        _ => None,
    }
}

fn parse_length_percentage_auto_value(value: &PropertyValue) -> Option<LengthPercentageAuto> {
    match value {
        PropertyValue::Length(val, unit) => {
            match unit {
                LengthUnit::Px => Some(LengthPercentageAuto::length(*val)),
                LengthUnit::Percent => Some(LengthPercentageAuto::percent(*val / 100.0)),
                _ => Some(LengthPercentageAuto::length(*val)),
            }
        }
        PropertyValue::String(val) => {
            if val == "auto" {
                Some(LengthPercentageAuto::AUTO)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn parse_length_percentage_value(value: &PropertyValue) -> Option<LengthPercentage> {
    match value {
        PropertyValue::Length(val, unit) => {
            match unit {
                LengthUnit::Px => Some(length(*val)),
                LengthUnit::Percent => Some(percent(*val / 100.0)),
                _ => Some(length(*val)), // Default to pixels
            }
        }
        PropertyValue::String(val) => {
            if val == "auto" {
                None
            } else {
                None
            }
        }
        _ => None,
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::config::LayoutConfig;

    #[test]
    fn test_layout_engine_creation() {
        let config = LayoutConfig::default();
        let engine = LayoutEngine::new(config);
        assert_eq!(engine.metrics.computations_performed, 0);
    }

    #[test]
    fn test_convert_computed_style() {
        let computed_style = ComputedStyle {
            element_id: 1,
            properties: HashMap::new(),
            element_info: crate::style::computed::ElementInfo {
                tag_name: "div".to_string(),
                id: None,
                classes: Vec::new(),
                attributes: HashMap::new(),
            },
            specificity_map: HashMap::new(),
        };
        
        let taffy_style = convert_computed_style_to_taffy(&computed_style);
        assert_eq!(taffy_style.display, Display::Block);
    }

    #[test]
    fn test_parse_dimension_value() {
        let value = PropertyValue::Length(100.0, LengthUnit::Px);
        let dimension = parse_dimension_value(&value);
        assert!(dimension.is_some());
        
        let auto_value = PropertyValue::String("auto".to_string());
        let auto_dimension = parse_dimension_value(&auto_value);
        assert!(auto_dimension.is_some());
    }
}