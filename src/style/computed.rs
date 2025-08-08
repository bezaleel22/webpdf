//! # Computed Style System
//!
//! This module implements computed style generation from cascaded CSS rules.
//! It handles CSS value computation, inheritance, and property validation.

use crate::parser::{Declaration};
use crate::style::{ElementId, StyleContext, cascade::{CascadeResult, CascadedRule}};
use crate::utils::{WebPdfError, WebPdfResult, config::StyleConfig};
use std::collections::HashMap;
use std::fmt;

/// System for generating computed styles from cascaded rules
#[derive(Debug)]
pub struct ComputedStyleSystem {
    /// Configuration for style computation
    config: StyleConfig,
    /// Property value resolver
    value_resolver: PropertyValueResolver,
    /// Default values for CSS properties
    defaults: DefaultValueProvider,
}

/// Complete set of computed styles for all elements
#[derive(Debug, Clone)]
pub struct ComputedStyleSet {
    /// Computed styles per element
    styles: HashMap<ElementId, ComputedStyle>,
    /// Inheritance chains for elements
    inheritance_chains: HashMap<ElementId, Vec<ElementId>>,
}

/// Computed style for a single element
#[derive(Debug, Clone)]
pub struct ComputedStyle {
    /// Element identifier
    pub element_id: ElementId,
    /// Computed CSS properties
    pub properties: HashMap<String, PropertyValue>,
    /// Element metadata
    pub element_info: ElementInfo,
    /// Specificity map for debugging
    pub specificity_map: HashMap<String, u32>,
}

impl ComputedStyle {
    /// Get font size from computed properties, defaulting to 16px
    pub fn get_font_size(&self) -> Option<f32> {
        if let Some(PropertyValue::Length(size, LengthUnit::Px)) = self.properties.get("font-size") {
            Some(*size)
        } else {
            None
        }
    }

    /// Get line height from computed properties, defaulting to 1.4
    pub fn get_line_height(&self) -> Option<f32> {
        match self.properties.get("line-height") {
            Some(PropertyValue::Length(height, LengthUnit::Px)) => {
                // If line-height is in pixels, calculate ratio relative to font-size
                let font_size = self.get_font_size().unwrap_or(16.0);
                Some(height / font_size)
            }
            Some(PropertyValue::String(val)) => {
                // Parse numeric line-height like "1.4", "1.2", etc.
                val.parse::<f32>().ok()
            }
            Some(PropertyValue::Keyword(keyword)) => {
                match keyword.as_str() {
                    "normal" => Some(1.4),
                    _ => Some(1.4),
                }
            }
            _ => None,
        }
    }
}

/// Information about an element for style computation
#[derive(Debug, Clone)]
pub struct ElementInfo {
    /// HTML tag name
    pub tag_name: String,
    /// Element ID attribute
    pub id: Option<String>,
    /// CSS classes
    pub classes: Vec<String>,
    /// All element attributes
    pub attributes: HashMap<String, String>,
}

/// Computed CSS property value with type information
#[derive(Debug, Clone)]
pub enum PropertyValue {
    /// String value (generic)
    String(String),
    /// Numeric value with unit
    Length(f32, LengthUnit),
    /// Color value
    Color(ColorValue),
    /// Font family list
    FontFamily(Vec<String>),
    /// Keyword value
    Keyword(String),
    /// Boolean value (for internal properties)
    Boolean(bool),
    /// Multiple values (for shorthand properties)
    Multiple(Vec<PropertyValue>),
    /// Initial/inherit/unset keywords
    Special(SpecialValue),
}

/// CSS length units
#[derive(Debug, Clone, PartialEq)]
pub enum LengthUnit {
    /// Pixels
    Px,
    /// Points (1/72 inch)
    Pt,
    /// Ems (relative to font size)
    Em,
    /// Root ems (relative to root font size)
    Rem,
    /// Percentage
    Percent,
    /// Inches
    In,
    /// Centimeters
    Cm,
    /// Millimeters
    Mm,
}

/// CSS color value
#[derive(Debug, Clone)]
pub struct ColorValue {
    /// Red component (0-255)
    pub r: u8,
    /// Green component (0-255)
    pub g: u8,
    /// Blue component (0-255)
    pub b: u8,
    /// Alpha component (0.0-1.0)
    pub alpha: f32,
}

/// Special CSS values
#[derive(Debug, Clone, PartialEq)]
pub enum SpecialValue {
    /// Use initial value
    Initial,
    /// Inherit from parent
    Inherit,
    /// Unset (inherit if inheritable, initial otherwise)
    Unset,
    /// Revert to user agent styles
    Revert,
}

/// Property value resolver for CSS value computation
#[derive(Debug)]
pub struct PropertyValueResolver {
    /// Font size for em/rem calculations
    font_size: f32,
    /// Root font size for rem calculations
    root_font_size: f32,
}

/// Provider of default CSS property values
#[derive(Debug)]
pub struct DefaultValueProvider {
    /// Default values by property name
    pub defaults: HashMap<String, PropertyValue>,
}

impl ComputedStyleSystem {
    /// Create a new computed style system
    pub fn new(config: StyleConfig) -> Self {
        Self {
            config,
            value_resolver: PropertyValueResolver::new(),
            defaults: DefaultValueProvider::new(),
        }
    }

    /// Generate computed styles from cascade results
    pub fn generate_computed_styles(
        &mut self,
        document: &crate::parser::ParsedDocument,
        cascade_result: &CascadeResult,
        context: &StyleContext,
    ) -> WebPdfResult<ComputedStyleSet> {
        let mut computed_styles = HashMap::new();
        let mut inheritance_chains = HashMap::new();

        // Process elements in cascade order to ensure inheritance works correctly
        let elements = cascade_result.elements_in_cascade_order();
        
        for element_id in elements {
            let computed_style = self.compute_element_style(
                element_id,
                cascade_result,
                &computed_styles,
                context,
            )?;
            
            // Build inheritance chain
            let inheritance_chain = self.build_inheritance_chain(element_id, cascade_result);
            inheritance_chains.insert(element_id, inheritance_chain);
            
            computed_styles.insert(element_id, computed_style);
        }

        Ok(ComputedStyleSet {
            styles: computed_styles,
            inheritance_chains,
        })
    }

    /// Compute styles for a single element
    fn compute_element_style(
        &mut self,
        element_id: ElementId,
        cascade_result: &CascadeResult,
        existing_styles: &HashMap<ElementId, ComputedStyle>,
        context: &StyleContext,
    ) -> WebPdfResult<ComputedStyle> {
        let empty_rules = Vec::new();
        let rules = cascade_result.rules_for_element(element_id).unwrap_or(&empty_rules);
        let element_info = cascade_result.element_info(element_id).ok_or_else(|| {
            WebPdfError::StyleCascadeError {
                message: format!("No element info found for element {}", element_id),
            }
        })?;

        let mut properties = HashMap::new();
        let mut specificity_map = HashMap::new();

        // Start with default values
        self.apply_default_values(&mut properties, &element_info.tag_name);

        // Apply inheritance first
        if let Some(parent_id) = cascade_result.parent_element(element_id) {
            if let Some(parent_style) = existing_styles.get(&parent_id) {
                self.apply_inheritance(&mut properties, parent_style);
            }
        }

        // Apply cascaded rules in order
        for cascaded_rule in rules {
            for declaration in &cascaded_rule.rule.declarations {
                let computed_value = self.compute_property_value(
                    &declaration.property,
                    &declaration.value,
                    &properties,
                    context,
                )?;

                properties.insert(declaration.property.clone(), computed_value);
                specificity_map.insert(declaration.property.clone(), cascaded_rule.rule.specificity);
            }
        }

        // Resolve computed values that depend on other properties
        self.resolve_dependent_values(&mut properties, context)?;

        Ok(ComputedStyle {
            element_id,
            properties,
            element_info: ElementInfo {
                tag_name: element_info.tag_name.clone(),
                id: element_info.id.clone(),
                classes: element_info.classes.clone(),
                attributes: element_info.attributes.clone(),
            },
            specificity_map,
        })
    }

    /// Apply default values for the element type
    fn apply_default_values(&self, properties: &mut HashMap<String, PropertyValue>, tag_name: &str) {
        // Apply universal defaults
        for (property, value) in self.defaults.defaults.iter() {
            properties.insert(property.clone(), value.clone());
        }

        // Apply tag-specific defaults
        match tag_name {
            "h1" => {
                properties.insert("font-size".to_string(), PropertyValue::Length(32.0, LengthUnit::Px));
                properties.insert("font-weight".to_string(), PropertyValue::Keyword("bold".to_string()));
                properties.insert("margin-top".to_string(), PropertyValue::Length(16.0, LengthUnit::Px));
                properties.insert("margin-bottom".to_string(), PropertyValue::Length(16.0, LengthUnit::Px));
            }
            "h2" => {
                properties.insert("font-size".to_string(), PropertyValue::Length(24.0, LengthUnit::Px));
                properties.insert("font-weight".to_string(), PropertyValue::Keyword("bold".to_string()));
                properties.insert("margin-top".to_string(), PropertyValue::Length(12.0, LengthUnit::Px));
                properties.insert("margin-bottom".to_string(), PropertyValue::Length(12.0, LengthUnit::Px));
            }
            "h3" => {
                properties.insert("font-size".to_string(), PropertyValue::Length(18.0, LengthUnit::Px));
                properties.insert("font-weight".to_string(), PropertyValue::Keyword("bold".to_string()));
                properties.insert("margin-top".to_string(), PropertyValue::Length(8.0, LengthUnit::Px));
                properties.insert("margin-bottom".to_string(), PropertyValue::Length(8.0, LengthUnit::Px));
            }
            "p" => {
                properties.insert("margin-top".to_string(), PropertyValue::Length(8.0, LengthUnit::Px));
                properties.insert("margin-bottom".to_string(), PropertyValue::Length(8.0, LengthUnit::Px));
            }
            "strong" | "b" => {
                properties.insert("font-weight".to_string(), PropertyValue::Keyword("bold".to_string()));
            }
            "em" | "i" => {
                properties.insert("font-style".to_string(), PropertyValue::Keyword("italic".to_string()));
            }
            _ => {}
        }
    }

    /// Apply inherited values from parent element
    fn apply_inheritance(&self, properties: &mut HashMap<String, PropertyValue>, parent_style: &ComputedStyle) {
        let inheritable_properties = [
            "color", "font-family", "font-size", "font-style", "font-weight",
            "line-height", "text-align", "text-indent", "text-transform",
            "white-space", "word-spacing", "letter-spacing", "visibility",
        ];

        for property in &inheritable_properties {
            if let Some(parent_value) = parent_style.properties.get(*property) {
                // Only inherit if current value is initial or not set
                if !properties.contains_key(*property) {
                    properties.insert(property.to_string(), parent_value.clone());
                }
            }
        }
    }

    /// Compute a property value from CSS text
    fn compute_property_value(
        &mut self,
        property: &str,
        value: &str,
        current_properties: &HashMap<String, PropertyValue>,
        context: &StyleContext,
    ) -> WebPdfResult<PropertyValue> {
        let value = value.trim();

        // Handle special values
        match value {
            "initial" => return Ok(PropertyValue::Special(SpecialValue::Initial)),
            "inherit" => return Ok(PropertyValue::Special(SpecialValue::Inherit)),
            "unset" => return Ok(PropertyValue::Special(SpecialValue::Unset)),
            "revert" => return Ok(PropertyValue::Special(SpecialValue::Revert)),
            _ => {}
        }

        // Parse based on property type
        match property {
            "color" | "background-color" | "border-color" => {
                self.value_resolver.parse_color(value)
            }
            "font-size" | "width" | "height" | "margin" | "margin-top" | "margin-bottom" |
            "margin-left" | "margin-right" | "padding" | "padding-top" | "padding-bottom" |
            "padding-left" | "padding-right" | "border-width" | "top" | "bottom" |
            "left" | "right" => {
                self.value_resolver.parse_length(value, current_properties)
            }
            "font-family" => {
                self.value_resolver.parse_font_family(value)
            }
            "font-weight" | "font-style" | "text-align" | "display" | "position" |
            "white-space" | "text-transform" | "visibility" => {
                Ok(PropertyValue::Keyword(value.to_string()))
            }
            _ => {
                // Default to string value for unknown properties
                Ok(PropertyValue::String(value.to_string()))
            }
        }
    }

    /// Resolve values that depend on other computed properties
    fn resolve_dependent_values(
        &mut self,
        properties: &mut HashMap<String, PropertyValue>,
        context: &StyleContext,
    ) -> WebPdfResult<()> {
        // Resolve font-size for em/rem calculations
        if let Some(PropertyValue::Length(size, unit)) = properties.get("font-size") {
            match unit {
                LengthUnit::Em => {
                    let computed_size = size * self.value_resolver.font_size;
                    properties.insert("font-size".to_string(), PropertyValue::Length(computed_size, LengthUnit::Px));
                }
                LengthUnit::Rem => {
                    let computed_size = size * self.value_resolver.root_font_size;
                    properties.insert("font-size".to_string(), PropertyValue::Length(computed_size, LengthUnit::Px));
                }
                _ => {}
            }
        }

        // Update resolver font size for em calculations
        if let Some(PropertyValue::Length(size, LengthUnit::Px)) = properties.get("font-size") {
            self.value_resolver.font_size = *size;
        }

        Ok(())
    }

    /// Build inheritance chain for an element
    fn build_inheritance_chain(&self, element_id: ElementId, cascade_result: &CascadeResult) -> Vec<ElementId> {
        let mut chain = Vec::new();
        let mut current_id = Some(element_id);

        while let Some(id) = current_id {
            chain.push(id);
            current_id = cascade_result.parent_element(id);
        }

        chain.reverse(); // Root first, element last
        chain
    }

    /// Update computed style for a single element (for incremental updates)
    pub fn update_element_computed_style(
        &mut self,
        element_id: ElementId,
        style_changes: &[Declaration],
        computed_styles: &mut ComputedStyleSet,
        context: &StyleContext,
    ) -> WebPdfResult<()> {
        if let Some(computed_style) = computed_styles.styles.get_mut(&element_id) {
            for declaration in style_changes {
                let computed_value = self.compute_property_value(
                    &declaration.property,
                    &declaration.value,
                    &computed_style.properties,
                    context,
                )?;
                computed_style.properties.insert(declaration.property.clone(), computed_value);
            }
        }

        Ok(())
    }
}

impl PropertyValueResolver {
    pub fn new() -> Self {
        Self {
            font_size: 16.0, // Default font size
            root_font_size: 16.0,
        }
    }

    pub fn parse_color(&self, value: &str) -> WebPdfResult<PropertyValue> {
        let color = match value {
            "black" => ColorValue { r: 0, g: 0, b: 0, alpha: 1.0 },
            "white" => ColorValue { r: 255, g: 255, b: 255, alpha: 1.0 },
            "red" => ColorValue { r: 255, g: 0, b: 0, alpha: 1.0 },
            "green" => ColorValue { r: 0, g: 128, b: 0, alpha: 1.0 },
            "blue" => ColorValue { r: 0, g: 0, b: 255, alpha: 1.0 },
            "transparent" => ColorValue { r: 0, g: 0, b: 0, alpha: 0.0 },
            _ => {
                if value.starts_with('#') && value.len() == 7 {
                    // Parse hex color
                    let r = u8::from_str_radix(&value[1..3], 16).unwrap_or(0);
                    let g = u8::from_str_radix(&value[3..5], 16).unwrap_or(0);
                    let b = u8::from_str_radix(&value[5..7], 16).unwrap_or(0);
                    ColorValue { r, g, b, alpha: 1.0 }
                } else {
                    // Default to black for invalid colors
                    ColorValue { r: 0, g: 0, b: 0, alpha: 1.0 }
                }
            }
        };

        Ok(PropertyValue::Color(color))
    }

    pub fn parse_length(&self, value: &str, _current_properties: &HashMap<String, PropertyValue>) -> WebPdfResult<PropertyValue> {
        if let Some(caps) = regex::Regex::new(r"^(-?\d*\.?\d+)(px|pt|em|rem|%|in|cm|mm)?$")
            .unwrap()
            .captures(value)
        {
            let number: f32 = caps.get(1).unwrap().as_str().parse().unwrap_or(0.0);
            let unit = match caps.get(2).map(|m| m.as_str()).unwrap_or("px") {
                "px" => LengthUnit::Px,
                "pt" => LengthUnit::Pt,
                "em" => LengthUnit::Em,
                "rem" => LengthUnit::Rem,
                "%" => LengthUnit::Percent,
                "in" => LengthUnit::In,
                "cm" => LengthUnit::Cm,
                "mm" => LengthUnit::Mm,
                _ => LengthUnit::Px,
            };

            Ok(PropertyValue::Length(number, unit))
        } else {
            Ok(PropertyValue::String(value.to_string()))
        }
    }

    pub fn parse_font_family(&self, value: &str) -> WebPdfResult<PropertyValue> {
        let families: Vec<String> = value
            .split(',')
            .map(|s| s.trim().trim_matches('"').trim_matches('\'').to_string())
            .collect();

        Ok(PropertyValue::FontFamily(families))
    }
}

impl DefaultValueProvider {
    pub fn new() -> Self {
        let mut defaults = HashMap::new();

        // CSS default values
        defaults.insert("color".to_string(), PropertyValue::Color(ColorValue { r: 0, g: 0, b: 0, alpha: 1.0 }));
        defaults.insert("font-family".to_string(), PropertyValue::FontFamily(vec!["serif".to_string()]));
        defaults.insert("font-size".to_string(), PropertyValue::Length(16.0, LengthUnit::Px));
        defaults.insert("font-weight".to_string(), PropertyValue::Keyword("normal".to_string()));
        defaults.insert("font-style".to_string(), PropertyValue::Keyword("normal".to_string()));
        defaults.insert("line-height".to_string(), PropertyValue::Keyword("normal".to_string()));
        defaults.insert("text-align".to_string(), PropertyValue::Keyword("left".to_string()));
        defaults.insert("display".to_string(), PropertyValue::Keyword("block".to_string()));
        defaults.insert("position".to_string(), PropertyValue::Keyword("static".to_string()));
        defaults.insert("margin".to_string(), PropertyValue::Length(0.0, LengthUnit::Px));
        defaults.insert("padding".to_string(), PropertyValue::Length(0.0, LengthUnit::Px));

        Self { defaults }
    }
}

impl ComputedStyleSet {
    /// Get computed style for an element
    pub fn get_style(&self, element_id: ElementId) -> Option<&ComputedStyle> {
        self.styles.get(&element_id)
    }

    /// Get all styles
    pub fn styles(&self) -> &HashMap<ElementId, ComputedStyle> {
        &self.styles
    }

    /// Get inheritance chain for an element
    pub fn get_inheritance_chain(&self, element_id: ElementId) -> Vec<ElementId> {
        self.inheritance_chains.get(&element_id).cloned().unwrap_or_default()
    }
}

impl fmt::Display for PropertyValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PropertyValue::String(s) => write!(f, "{}", s),
            PropertyValue::Length(val, unit) => write!(f, "{}{:?}", val, unit),
            PropertyValue::Color(color) => write!(f, "rgba({}, {}, {}, {})", color.r, color.g, color.b, color.alpha),
            PropertyValue::FontFamily(families) => write!(f, "{}", families.join(", ")),
            PropertyValue::Keyword(keyword) => write!(f, "{}", keyword),
            PropertyValue::Boolean(b) => write!(f, "{}", b),
            PropertyValue::Multiple(values) => {
                let strs: Vec<String> = values.iter().map(|v| v.to_string()).collect();
                write!(f, "{}", strs.join(" "))
            }
            PropertyValue::Special(special) => write!(f, "{:?}", special),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_parsing() {
        let resolver = PropertyValueResolver::new();
        
        let color = resolver.parse_color("red").unwrap();
        if let PropertyValue::Color(c) = color {
            assert_eq!(c.r, 255);
            assert_eq!(c.g, 0);
            assert_eq!(c.b, 0);
        }

        let color = resolver.parse_color("#ff0000").unwrap();
        if let PropertyValue::Color(c) = color {
            assert_eq!(c.r, 255);
            assert_eq!(c.g, 0);
            assert_eq!(c.b, 0);
        }
    }

    #[test]
    fn test_length_parsing() {
        let resolver = PropertyValueResolver::new();
        let properties = HashMap::new();
        
        let length = resolver.parse_length("16px", &properties).unwrap();
        if let PropertyValue::Length(val, unit) = length {
            assert_eq!(val, 16.0);
            assert_eq!(unit, LengthUnit::Px);
        }

        let length = resolver.parse_length("1.5em", &properties).unwrap();
        if let PropertyValue::Length(val, unit) = length {
            assert_eq!(val, 1.5);
            assert_eq!(unit, LengthUnit::Em);
        }
    }

    #[test]
    fn test_font_family_parsing() {
        let resolver = PropertyValueResolver::new();
        
        let font = resolver.parse_font_family("Arial, sans-serif").unwrap();
        if let PropertyValue::FontFamily(families) = font {
            assert_eq!(families, vec!["Arial", "sans-serif"]);
        }
    }
}