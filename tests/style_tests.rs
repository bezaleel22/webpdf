//! Comprehensive tests for the Style Module (Phase 3)
//!
//! This test suite validates the CSS cascade engine, computed style system,
//! and style tree construction according to WebPDF architecture specifications.

use webpdf::parser::{HtmlParser, CssParser, ParserConfig, Stylesheet, StyleOrigin, CssRule, Declaration};
use webpdf::style::{StyleEngine, ElementId, StyleContext, StyleStage};
use webpdf::utils::config::StyleConfig;
use std::collections::HashMap;

#[test]
fn test_style_engine_creation() {
    let config = StyleConfig::default();
    let engine = StyleEngine::new(config);
    
    assert_eq!(engine.metrics().computations_performed, 0);
}

#[test]
fn test_css_cascade_specificity() {
    use webpdf::style::cascade::{SpecificityCalculator, CascadeEngine};
    
    let calc = SpecificityCalculator;
    
    // Test basic specificity calculations
    let spec = calc.calculate_specificity("div");
    assert_eq!(spec.elements, 1);
    assert_eq!(spec.classes, 0);
    assert_eq!(spec.ids, 0);
    
    let spec = calc.calculate_specificity(".class");
    assert_eq!(spec.classes, 1);
    assert_eq!(spec.elements, 0);
    
    let spec = calc.calculate_specificity("#id");
    assert_eq!(spec.ids, 1);
    assert_eq!(spec.elements, 0);
    
    let spec = calc.calculate_specificity("div.class#id");
    assert_eq!(spec.elements, 1);
    assert_eq!(spec.classes, 1);
    assert_eq!(spec.ids, 1);
    
    // Test specificity ordering
    let spec1 = calc.calculate_specificity("div");
    let spec2 = calc.calculate_specificity(".class");
    let spec3 = calc.calculate_specificity("#id");
    
    assert!(spec1 < spec2);
    assert!(spec2 < spec3);
}

#[test]
fn test_property_value_parsing() {
    use webpdf::style::computed::{PropertyValueResolver, PropertyValue, ColorValue, LengthUnit};
    
    let resolver = PropertyValueResolver::new();
    
    // Test color parsing
    let color = resolver.parse_color("red").unwrap();
    if let PropertyValue::Color(c) = color {
        assert_eq!(c.r, 255);
        assert_eq!(c.g, 0);
        assert_eq!(c.b, 0);
        assert_eq!(c.alpha, 1.0);
    } else {
        panic!("Expected color value");
    }
    
    let color = resolver.parse_color("#ff0000").unwrap();
    if let PropertyValue::Color(c) = color {
        assert_eq!(c.r, 255);
        assert_eq!(c.g, 0);
        assert_eq!(c.b, 0);
    } else {
        panic!("Expected color value");
    }
    
    // Test length parsing
    let properties = HashMap::new();
    let length = resolver.parse_length("16px", &properties).unwrap();
    if let PropertyValue::Length(val, unit) = length {
        assert_eq!(val, 16.0);
        assert_eq!(unit, LengthUnit::Px);
    } else {
        panic!("Expected length value");
    }
    
    let length = resolver.parse_length("1.5em", &properties).unwrap();
    if let PropertyValue::Length(val, unit) = length {
        assert_eq!(val, 1.5);
        assert_eq!(unit, LengthUnit::Em);
    } else {
        panic!("Expected length value");
    }
    
    // Test font family parsing
    let font = resolver.parse_font_family("Arial, sans-serif").unwrap();
    if let PropertyValue::FontFamily(families) = font {
        assert_eq!(families, vec!["Arial", "sans-serif"]);
    } else {
        panic!("Expected font family value");
    }
}

#[test]
fn test_inheritance_detection() {
    use webpdf::style::cascade::CascadeEngine;
    
    let config = StyleConfig::default();
    let engine = CascadeEngine::new(config);
    
    // Test inheritable properties
    assert!(engine.is_inheritable_property("color"));
    assert!(engine.is_inheritable_property("font-family"));
    assert!(engine.is_inheritable_property("font-size"));
    assert!(engine.is_inheritable_property("line-height"));
    
    // Test non-inheritable properties
    assert!(!engine.is_inheritable_property("margin"));
    assert!(!engine.is_inheritable_property("padding"));
    assert!(!engine.is_inheritable_property("border"));
    assert!(!engine.is_inheritable_property("background"));
}

#[test]
fn test_inline_style_parsing() {
    use webpdf::style::cascade::CascadeEngine;
    
    let config = StyleConfig::default();
    let engine = CascadeEngine::new(config);
    
    // Test basic inline style parsing
    let declarations = engine.parse_inline_style("color: red; font-size: 16px").unwrap();
    assert_eq!(declarations.len(), 2);
    
    assert_eq!(declarations[0].property, "color");
    assert_eq!(declarations[0].value, "red");
    assert!(!declarations[0].important);
    
    assert_eq!(declarations[1].property, "font-size");
    assert_eq!(declarations[1].value, "16px");
    assert!(!declarations[1].important);
    
    // Test !important parsing
    let declarations = engine.parse_inline_style("color: blue !important").unwrap();
    assert_eq!(declarations.len(), 1);
    assert_eq!(declarations[0].property, "color");
    assert_eq!(declarations[0].value, "blue");
    assert!(declarations[0].important);
    
    // Test empty and malformed styles
    let declarations = engine.parse_inline_style("").unwrap();
    assert_eq!(declarations.len(), 0);
    
    let declarations = engine.parse_inline_style("invalid-no-colon").unwrap();
    assert_eq!(declarations.len(), 0);
}

#[test]
fn test_styled_node_creation() {
    use webpdf::style::tree::{StyledNode, StyledNodeType, LayoutCache};
    use webpdf::style::computed::{ComputedStyle, ElementInfo};
    use std::collections::HashMap;
    
    let node = StyledNode {
        node_id: 0,
        node_type: StyledNodeType::Element {
            tag_name: "div".to_string(),
            attributes: HashMap::new(),
        },
        computed_style: ComputedStyle {
            element_id: 0,
            properties: HashMap::new(),
            element_info: ElementInfo {
                tag_name: "div".to_string(),
                id: None,
                classes: Vec::new(),
                attributes: HashMap::new(),
            },
            specificity_map: HashMap::new(),
        },
        children: Vec::new(),
        parent_id: None,
        layout_cache: LayoutCache::default(),
    };
    
    assert!(node.is_element_node());
    assert!(!node.is_text_node());
    assert_eq!(node.tag_name(), Some("div"));
    assert_eq!(node.text_content(), None);
}

#[test]
fn test_text_node_operations() {
    use webpdf::style::tree::{StyledNode, StyledNodeType, LayoutCache};
    use webpdf::style::computed::{ComputedStyle, ElementInfo};
    use std::collections::HashMap;
    
    let text_node = StyledNode {
        node_id: 1,
        node_type: StyledNodeType::Text {
            content: "Hello, World!".to_string(),
            needs_shaping: false,
        },
        computed_style: ComputedStyle {
            element_id: 1,
            properties: HashMap::new(),
            element_info: ElementInfo {
                tag_name: "text".to_string(),
                id: None,
                classes: Vec::new(),
                attributes: HashMap::new(),
            },
            specificity_map: HashMap::new(),
        },
        children: Vec::new(),
        parent_id: Some(0),
        layout_cache: LayoutCache::default(),
    };
    
    assert!(!text_node.is_element_node());
    assert!(text_node.is_text_node());
    assert_eq!(text_node.tag_name(), None);
    assert_eq!(text_node.text_content(), Some("Hello, World!"));
}

#[test]
fn test_css_rule_ordering() {
    use webpdf::parser::{CssRule, Declaration};
    
    let mut rules = vec![
        CssRule::new("div", vec![Declaration::new("color", "red")]),      // specificity: 1
        CssRule::new(".class", vec![Declaration::new("color", "blue")]),  // specificity: 16
        CssRule::new("#id", vec![Declaration::new("color", "green")]),    // specificity: 256
    ];
    
    // Check initial specificities
    assert_eq!(rules[0].specificity, 1);
    assert_eq!(rules[1].specificity, 16);
    assert_eq!(rules[2].specificity, 256);
    
    // Sort by specificity
    rules.sort_by_key(|rule| rule.specificity);
    
    assert_eq!(rules[0].specificity, 1);
    assert_eq!(rules[1].specificity, 16);
    assert_eq!(rules[2].specificity, 256);
}

#[test]
fn test_default_value_application() {
    use webpdf::style::computed::{DefaultValueProvider, PropertyValue, ColorValue, LengthUnit};
    
    let defaults = DefaultValueProvider::new();
    
    // Test that default values are properly set
    assert!(defaults.defaults.contains_key("color"));
    assert!(defaults.defaults.contains_key("font-family"));
    assert!(defaults.defaults.contains_key("font-size"));
    
    // Test default color value
    if let Some(PropertyValue::Color(color)) = defaults.defaults.get("color") {
        assert_eq!(color.r, 0);
        assert_eq!(color.g, 0);
        assert_eq!(color.b, 0);
        assert_eq!(color.alpha, 1.0);
    } else {
        panic!("Expected default color value");
    }
    
    // Test default font size
    if let Some(PropertyValue::Length(size, unit)) = defaults.defaults.get("font-size") {
        assert_eq!(*size, 16.0);
        assert_eq!(*unit, LengthUnit::Px);
    } else {
        panic!("Expected default font size value");
    }
}

#[test]
fn test_text_shaping_detection() {
    use webpdf::style::tree::StyleTreeBuilder;
    
    let config = StyleConfig::default();
    let builder = StyleTreeBuilder::new(config);
    
    // Test ASCII text (no shaping needed)
    assert!(!builder.text_needs_shaping("Hello World"));
    assert!(!builder.text_needs_shaping("Simple text 123"));
    
    // Test non-ASCII text (shaping needed)
    assert!(builder.text_needs_shaping("Hello 世界"));
    assert!(builder.text_needs_shaping("مرحبا"));
    
    // Test control characters (shaping needed)
    assert!(builder.text_needs_shaping("Text\nwith\tcontrol"));
    assert!(builder.text_needs_shaping("Line\rbreak"));
}

#[test]
fn test_style_engine_metrics() {
    let config = StyleConfig::default();
    let mut engine = StyleEngine::new(config);
    
    // Test initial metrics
    let metrics = engine.metrics();
    assert_eq!(metrics.computations_performed, 0);
    assert_eq!(metrics.total_time_ms(), 0);
    
    // Test metrics reset
    engine.reset_metrics();
    let metrics = engine.metrics();
    assert_eq!(metrics.computations_performed, 0);
}

#[test]
fn test_cache_operations() {
    let config = StyleConfig::default();
    let mut engine = StyleEngine::new(config);
    
    // Test cache clearing
    engine.clear_cache();
    
    // Cache should be empty after clearing
    // Note: We can't directly test cache contents due to encapsulation,
    // but this ensures the method doesn't panic
}

#[test]
fn test_media_context_creation() {
    use webpdf::style::{MediaContext};
    
    let context = MediaContext::default();
    assert_eq!(context.viewport_width, 0.0);
    assert_eq!(context.viewport_height, 0.0);
    assert_eq!(context.device_pixel_ratio, 0.0);
    assert!(context.media_features.is_empty());
}

#[test]
fn test_style_config_extensions() {
    let config = StyleConfig::default();
    
    // Test viewport getters with defaults
    assert_eq!(config.viewport_width(), 800.0);
    assert_eq!(config.viewport_height(), 600.0);
    
    // Test with custom values
    let mut config = StyleConfig::default();
    config.viewport_width = Some(1024.0);
    config.viewport_height = Some(768.0);
    
    assert_eq!(config.viewport_width(), 1024.0);
    assert_eq!(config.viewport_height(), 768.0);
}

#[test]
fn test_property_value_display() {
    use webpdf::style::computed::{PropertyValue, ColorValue, LengthUnit};
    
    // Test string value display
    let value = PropertyValue::String("test".to_string());
    assert_eq!(format!("{}", value), "test");
    
    // Test length value display
    let value = PropertyValue::Length(16.0, LengthUnit::Px);
    assert_eq!(format!("{}", value), "16Px");
    
    // Test color value display
    let value = PropertyValue::Color(ColorValue { r: 255, g: 0, b: 0, alpha: 1.0 });
    assert_eq!(format!("{}", value), "rgba(255, 0, 0, 1)");
    
    // Test font family display
    let value = PropertyValue::FontFamily(vec!["Arial".to_string(), "sans-serif".to_string()]);
    assert_eq!(format!("{}", value), "Arial, sans-serif");
    
    // Test keyword display
    let value = PropertyValue::Keyword("bold".to_string());
    assert_eq!(format!("{}", value), "bold");
}

#[cfg(test)]
mod integration_tests {
    use super::*;
    
    #[test]
    fn test_complete_style_pipeline() {
        // This test would require a complete document parsing pipeline
        // For now, we test the components in isolation
        let config = StyleConfig::default();
        let mut engine = StyleEngine::new(config);
        
        // Test that the engine can be created and used
        assert_eq!(engine.metrics().computations_performed, 0);
        
        // Clear cache (should not panic)
        engine.clear_cache();
        
        // Reset metrics (should not panic)
        engine.reset_metrics();
    }
}