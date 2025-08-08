//! # CSS Box Model Implementation
//! 
//! This module provides complete CSS box model support with margin, border, padding,
//! and content areas according to the CSS specification.

use crate::style::{ComputedStyle, PropertyValue};
use crate::style::computed::{LengthUnit, ElementInfo};
use crate::utils::{WebPdfError, WebPdfResult};
use taffy::Size;

/// CSS box sizing model
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BoxSizing {
    /// Content box sizing (default) - width/height applies to content area
    ContentBox,
    /// Border box sizing - width/height includes padding and border
    BorderBox,
}

impl Default for BoxSizing {
    fn default() -> Self {
        Self::ContentBox
    }
}

/// Box edge values (margin, border, padding)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoxEdges {
    /// Top edge value
    pub top: f32,
    /// Right edge value
    pub right: f32,
    /// Bottom edge value
    pub bottom: f32,
    /// Left edge value
    pub left: f32,
}

impl Default for BoxEdges {
    fn default() -> Self {
        Self::zero()
    }
}

impl BoxEdges {
    /// Create zero edges
    pub fn zero() -> Self {
        Self {
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        }
    }

    /// Create uniform edges
    pub fn uniform(value: f32) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    /// Create edges from individual values
    pub fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self { top, right, bottom, left }
    }

    /// Get horizontal total (left + right)
    pub fn horizontal(&self) -> f32 {
        self.left + self.right
    }

    /// Get vertical total (top + bottom)
    pub fn vertical(&self) -> f32 {
        self.top + self.bottom
    }

    /// Get total size as Size<f32>
    pub fn total_size(&self) -> Size<f32> {
        Size {
            width: self.horizontal(),
            height: self.vertical(),
        }
    }
}

/// Complete CSS box model representation
#[derive(Debug, Clone, PartialEq)]
pub struct BoxModel {
    /// Content area size
    pub content: Size<f32>,
    /// Padding edges
    pub padding: BoxEdges,
    /// Border edges
    pub border: BoxEdges,
    /// Margin edges
    pub margin: BoxEdges,
    /// Box sizing model
    pub box_sizing: BoxSizing,
}

impl Default for BoxModel {
    fn default() -> Self {
        Self {
            content: Size::ZERO,
            padding: BoxEdges::zero(),
            border: BoxEdges::zero(),
            margin: BoxEdges::zero(),
            box_sizing: BoxSizing::ContentBox,
        }
    }
}

impl BoxModel {
    /// Create a new box model with content size
    pub fn new(content_size: Size<f32>) -> Self {
        Self {
            content: content_size,
            ..Default::default()
        }
    }

    /// Get padding box size (content + padding)
    pub fn padding_box_size(&self) -> Size<f32> {
        Size {
            width: self.content.width + self.padding.horizontal(),
            height: self.content.height + self.padding.vertical(),
        }
    }

    /// Get border box size (content + padding + border)
    pub fn border_box_size(&self) -> Size<f32> {
        Size {
            width: self.content.width + self.padding.horizontal() + self.border.horizontal(),
            height: self.content.height + self.padding.vertical() + self.border.vertical(),
        }
    }

    /// Get margin box size (content + padding + border + margin)
    pub fn margin_box_size(&self) -> Size<f32> {
        Size {
            width: self.content.width + self.padding.horizontal() + self.border.horizontal() + self.margin.horizontal(),
            height: self.content.height + self.padding.vertical() + self.border.vertical() + self.margin.vertical(),
        }
    }

    /// Get the size that should be used for layout calculations
    pub fn layout_size(&self) -> Size<f32> {
        match self.box_sizing {
            BoxSizing::ContentBox => self.border_box_size(),
            BoxSizing::BorderBox => self.content,
        }
    }

    /// Calculate content size from specified width/height
    pub fn content_size_from_specified(&self, specified: Size<f32>) -> Size<f32> {
        match self.box_sizing {
            BoxSizing::ContentBox => specified,
            BoxSizing::BorderBox => Size {
                width: (specified.width - self.padding.horizontal() - self.border.horizontal()).max(0.0),
                height: (specified.height - self.padding.vertical() - self.border.vertical()).max(0.0),
            },
        }
    }

    /// Get intrinsic size including all box model components
    pub fn intrinsic_size(&self) -> Size<f32> {
        self.margin_box_size()
    }

    /// Get content area position relative to border box
    pub fn content_position(&self) -> (f32, f32) {
        (self.border.left + self.padding.left, self.border.top + self.padding.top)
    }

    /// Check if the box has any non-zero edges
    pub fn has_edges(&self) -> bool {
        !self.margin.eq(&BoxEdges::zero()) || 
        !self.border.eq(&BoxEdges::zero()) || 
        !self.padding.eq(&BoxEdges::zero())
    }
}

/// Box model calculator for computing box models from styles
pub struct BoxModelCalculator {
    /// Default font size for relative units
    default_font_size: f32,
}

impl Default for BoxModelCalculator {
    fn default() -> Self {
        Self::new()
    }
}

impl BoxModelCalculator {
    /// Create a new box model calculator
    pub fn new() -> Self {
        Self {
            default_font_size: 16.0,
        }
    }

    /// Set the default font size for relative unit calculations
    pub fn with_font_size(mut self, font_size: f32) -> Self {
        self.default_font_size = font_size;
        self
    }

    /// Compute box model from computed style and content size
    pub fn compute_box_model(
        &self,
        computed_style: &ComputedStyle,
        content_size: Size<f32>,
    ) -> WebPdfResult<BoxModel> {
        let mut box_model = BoxModel::new(content_size);

        // Extract box sizing
        box_model.box_sizing = self.extract_box_sizing(computed_style);

        // Extract padding
        box_model.padding = self.extract_padding(computed_style)?;

        // Extract border
        box_model.border = self.extract_border(computed_style)?;

        // Extract margin
        box_model.margin = self.extract_margin(computed_style)?;

        Ok(box_model)
    }

    /// Extract box sizing from computed style
    fn extract_box_sizing(&self, computed_style: &ComputedStyle) -> BoxSizing {
        computed_style.properties
            .get("box-sizing")
            .and_then(|value| match value {
                PropertyValue::String(sizing) => match sizing.as_str() {
                    "border-box" => Some(BoxSizing::BorderBox),
                    "content-box" => Some(BoxSizing::ContentBox),
                    _ => None,
                },
                _ => None,
            })
            .unwrap_or(BoxSizing::ContentBox)
    }

    /// Extract padding values from computed style
    fn extract_padding(&self, computed_style: &ComputedStyle) -> WebPdfResult<BoxEdges> {
        // Check for shorthand padding property first
        if let Some(padding) = computed_style.properties.get("padding") {
            let value = self.parse_length_value(padding)?;
            return Ok(BoxEdges::uniform(value));
        }

        // Extract individual padding properties
        let top = self.extract_edge_value(computed_style, "padding-top")?;
        let right = self.extract_edge_value(computed_style, "padding-right")?;
        let bottom = self.extract_edge_value(computed_style, "padding-bottom")?;
        let left = self.extract_edge_value(computed_style, "padding-left")?;

        Ok(BoxEdges::new(top, right, bottom, left))
    }

    /// Extract border values from computed style
    fn extract_border(&self, computed_style: &ComputedStyle) -> WebPdfResult<BoxEdges> {
        // For borders, we need to consider border-width, border-style, and border-color
        // For now, we'll focus on border-width
        
        // Check for shorthand border property
        if let Some(_border) = computed_style.properties.get("border") {
            // Parse shorthand border (simplified)
            let width = self.extract_edge_value(computed_style, "border-width")
                .unwrap_or(1.0); // Default border width
            return Ok(BoxEdges::uniform(width));
        }

        // Extract individual border-width properties
        let top = self.extract_edge_value(computed_style, "border-top-width")?;
        let right = self.extract_edge_value(computed_style, "border-right-width")?;
        let bottom = self.extract_edge_value(computed_style, "border-bottom-width")?;
        let left = self.extract_edge_value(computed_style, "border-left-width")?;

        Ok(BoxEdges::new(top, right, bottom, left))
    }

    /// Extract margin values from computed style
    fn extract_margin(&self, computed_style: &ComputedStyle) -> WebPdfResult<BoxEdges> {
        // Check for shorthand margin property first
        if let Some(margin) = computed_style.properties.get("margin") {
            // Handle "auto" margins (simplified - just use 0 for now)
            if let PropertyValue::String(val) = margin {
                if val == "auto" {
                    return Ok(BoxEdges::zero());
                }
            }
            let value = self.parse_length_value(margin)?;
            return Ok(BoxEdges::uniform(value));
        }

        // Extract individual margin properties
        let top = self.extract_edge_value(computed_style, "margin-top")?;
        let right = self.extract_edge_value(computed_style, "margin-right")?;
        let bottom = self.extract_edge_value(computed_style, "margin-bottom")?;
        let left = self.extract_edge_value(computed_style, "margin-left")?;

        Ok(BoxEdges::new(top, right, bottom, left))
    }

    /// Extract individual edge value from computed style
    fn extract_edge_value(&self, computed_style: &ComputedStyle, property: &str) -> WebPdfResult<f32> {
        computed_style.properties
            .get(property)
            .map(|value| self.parse_length_value(value))
            .unwrap_or(Ok(0.0))
    }

    /// Parse a length value from a property value
    fn parse_length_value(&self, value: &PropertyValue) -> WebPdfResult<f32> {
        match value {
            PropertyValue::Length(val, unit) => {
                Ok(match unit {
                    LengthUnit::Px => *val,
                    LengthUnit::Em => *val * self.default_font_size,
                    LengthUnit::Rem => *val * self.default_font_size,
                    LengthUnit::Pt => *val * 1.33, // Convert pt to px
                    LengthUnit::In => *val * 96.0, // Convert inches to px
                    LengthUnit::Cm => *val * 37.8, // Convert cm to px
                    LengthUnit::Mm => *val * 3.78, // Convert mm to px
                    LengthUnit::Percent => 0.0, // Percentage values need parent context
                    _ => *val, // Default to pixels
                })
            }
            PropertyValue::String(val) => {
                if val == "auto" {
                    Ok(0.0) // Simplified auto handling
                } else {
                    val.parse::<f32>().map_err(|_| WebPdfError::InvalidCssValue {
                        property: "length".to_string(),
                        value: val.clone(),
                    })
                }
            }
            _ => Err(WebPdfError::InvalidCssValue {
                property: "length".to_string(),
                value: value.to_string(),
            }),
        }
    }
}

/// Box constraints for layout calculations
#[derive(Debug, Clone, PartialEq)]
pub struct BoxConstraints {
    /// Minimum size constraints
    pub min_size: Size<f32>,
    /// Maximum size constraints
    pub max_size: Size<Option<f32>>,
    /// Available space
    pub available_space: Size<f32>,
}

impl Default for BoxConstraints {
    fn default() -> Self {
        Self {
            min_size: Size::ZERO,
            max_size: Size { width: None, height: None },
            available_space: Size { width: f32::INFINITY, height: f32::INFINITY },
        }
    }
}

impl BoxConstraints {
    /// Create new box constraints
    pub fn new(available_space: Size<f32>) -> Self {
        Self {
            available_space,
            ..Default::default()
        }
    }

    /// Set minimum size constraint
    pub fn with_min_size(mut self, min_size: Size<f32>) -> Self {
        self.min_size = min_size;
        self
    }

    /// Set maximum size constraint
    pub fn with_max_size(mut self, max_size: Size<Option<f32>>) -> Self {
        self.max_size = max_size;
        self
    }

    /// Constrain a size to these constraints
    pub fn constrain(&self, size: Size<f32>) -> Size<f32> {
        Size {
            width: size.width
                .max(self.min_size.width)
                .min(self.max_size.width.unwrap_or(f32::INFINITY))
                .min(self.available_space.width),
            height: size.height
                .max(self.min_size.height)
                .min(self.max_size.height.unwrap_or(f32::INFINITY))
                .min(self.available_space.height),
        }
    }

    /// Check if size satisfies constraints
    pub fn satisfies(&self, size: Size<f32>) -> bool {
        size.width >= self.min_size.width && 
        size.height >= self.min_size.height &&
        size.width <= self.max_size.width.unwrap_or(f32::INFINITY) &&
        size.height <= self.max_size.height.unwrap_or(f32::INFINITY) &&
        size.width <= self.available_space.width &&
        size.height <= self.available_space.height
    }
}

/// Layout box combining box model with positioning
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutBox {
    /// Box model
    pub box_model: BoxModel,
    /// Position relative to parent
    pub position: (f32, f32),
    /// Z-index for stacking
    pub z_index: i32,
    /// Whether the box establishes a new stacking context
    pub stacking_context: bool,
}

impl LayoutBox {
    /// Create new layout box
    pub fn new(box_model: BoxModel, position: (f32, f32)) -> Self {
        Self {
            box_model,
            position,
            z_index: 0,
            stacking_context: false,
        }
    }

    /// Get absolute content area bounds
    pub fn content_bounds(&self) -> (f32, f32, f32, f32) {
        let (content_x, content_y) = self.box_model.content_position();
        let abs_x = self.position.0 + content_x;
        let abs_y = self.position.1 + content_y;
        (abs_x, abs_y, self.box_model.content.width, self.box_model.content.height)
    }

    /// Get absolute border area bounds
    pub fn border_bounds(&self) -> (f32, f32, f32, f32) {
        let border_size = self.box_model.border_box_size();
        (self.position.0, self.position.1, border_size.width, border_size.height)
    }

    /// Get absolute margin area bounds
    pub fn margin_bounds(&self) -> (f32, f32, f32, f32) {
        let margin_size = self.box_model.margin_box_size();
        let margin_x = self.position.0 - self.box_model.margin.left;
        let margin_y = self.position.1 - self.box_model.margin.top;
        (margin_x, margin_y, margin_size.width, margin_size.height)
    }

    /// Check if a point is inside the border box
    pub fn contains_point(&self, x: f32, y: f32) -> bool {
        let (bx, by, bw, bh) = self.border_bounds();
        x >= bx && x < bx + bw && y >= by && y < by + bh
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::computed::{ComputedStyle, ElementInfo};
    use std::collections::HashMap;

    fn create_test_style() -> ComputedStyle {
        ComputedStyle {
            element_id: 0,
            properties: HashMap::new(),
            element_info: ElementInfo {
                tag_name: "div".to_string(),
                id: None,
                classes: Vec::new(),
                attributes: HashMap::new(),
            },
            specificity_map: HashMap::new(),
        }
    }

    #[test]
    fn test_box_edges() {
        let edges = BoxEdges::new(10.0, 20.0, 30.0, 40.0);
        assert_eq!(edges.horizontal(), 60.0);
        assert_eq!(edges.vertical(), 40.0);
    }

    #[test]
    fn test_box_model_sizes() {
        let content_size = Size { width: 100.0, height: 50.0 };
        let mut box_model = BoxModel::new(content_size);
        
        box_model.padding = BoxEdges::uniform(10.0);
        box_model.border = BoxEdges::uniform(2.0);
        box_model.margin = BoxEdges::uniform(5.0);

        assert_eq!(box_model.padding_box_size(), Size { width: 120.0, height: 70.0 });
        assert_eq!(box_model.border_box_size(), Size { width: 124.0, height: 74.0 });
        assert_eq!(box_model.margin_box_size(), Size { width: 134.0, height: 84.0 });
    }

    #[test]
    fn test_box_sizing() {
        let content_size = Size { width: 100.0, height: 50.0 };
        let mut box_model = BoxModel::new(content_size);
        box_model.padding = BoxEdges::uniform(10.0);
        box_model.border = BoxEdges::uniform(2.0);

        // Content box sizing
        box_model.box_sizing = BoxSizing::ContentBox;
        assert_eq!(box_model.layout_size(), Size { width: 124.0, height: 74.0 });

        // Border box sizing
        box_model.box_sizing = BoxSizing::BorderBox;
        assert_eq!(box_model.layout_size(), Size { width: 100.0, height: 50.0 });
    }

    #[test]
    fn test_box_model_calculator() {
        let calculator = BoxModelCalculator::new();
        let style = create_test_style();
        let content_size = Size { width: 100.0, height: 50.0 };

        let box_model = calculator.compute_box_model(&style, content_size).unwrap();
        assert_eq!(box_model.content, content_size);
        assert_eq!(box_model.box_sizing, BoxSizing::ContentBox);
    }
}