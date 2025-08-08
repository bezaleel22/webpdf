//! Step 3: Cascade rules using specificity and inheritance → compute ComputedStyle per node
//! 
//! This module implements CSS cascading by matching selectors to DOM elements,
//! applying specificity rules, and computing the final styles for each element.

use markup5ever_rcdom::{Handle, NodeData};
use std::collections::HashMap;
use crate::prototype::css_parser::{CSSRule, ElementInfo, selector_matches, parse_inline_style};

// Computed styles for an element
#[derive(Debug)]
/// Computed CSS styles for an HTML element
pub struct ComputedStyles {
    /// HTML element tag name
    pub element_name: String,
    /// Element ID attribute if present
    pub element_id: Option<String>,
    /// CSS classes applied to the element
    pub element_classes: Vec<String>,
    /// Final computed CSS property-value pairs
    pub styles: HashMap<String, String>,
}

/// Compute final CSS styles for all elements in the DOM tree
///
/// # Arguments
/// * `handle` - Root DOM node handle
/// * `rules` - CSS rules to apply
///
/// # Returns
/// Vector of computed styles for each element
pub fn compute_styles_for_elements(handle: &Handle, rules: &[CSSRule]) -> Vec<ComputedStyles> {
    let mut computed_styles = Vec::new();
    compute_styles_recursive(handle, rules, &mut computed_styles);
    computed_styles
}

fn compute_styles_recursive(handle: &Handle, rules: &[CSSRule], computed_styles: &mut Vec<ComputedStyles>) {
    match &handle.data {
        NodeData::Element { name, attrs, .. } => {
            let element_name = name.local.to_string();
            let attributes = attrs.borrow();
            
            // Extract element information
            let mut element_info = ElementInfo {
                tag_name: element_name.clone(),
                id: None,
                classes: Vec::new(),
                attributes: HashMap::new(),
            };
            
            for attr in attributes.iter() {
                let attr_name = attr.name.local.to_string();
                let attr_value = attr.value.to_string();
                
                match attr_name.as_str() {
                    "id" => element_info.id = Some(attr_value.clone()),
                    "class" => element_info.classes = attr_value.split_whitespace().map(|s| s.to_string()).collect(),
                    _ => {}
                }
                element_info.attributes.insert(attr_name, attr_value);
            }
            
            // Find matching CSS rules
            let mut matching_rules: Vec<&CSSRule> = Vec::new();
            
            for rule in rules {
                if selector_matches(&rule.selector, &element_info) {
                    matching_rules.push(rule);
                }
            }
            
            // Sort by specificity (lower specificity first, so higher overwrites)
            matching_rules.sort_by_key(|rule| rule.specificity);
            
            // Apply cascading - later rules (higher specificity) override earlier ones
            let mut final_styles = HashMap::new();
            for rule in matching_rules {
                for (property, value) in &rule.declarations {
                    final_styles.insert(property.clone(), value.clone());
                }
            }
            
            // Check for inline styles (style attribute) - highest specificity (1000)
            if let Some(inline_style) = element_info.attributes.get("style") {
                let inline_declarations = parse_inline_style(inline_style);
                for (property, value) in inline_declarations {
                    final_styles.insert(property, value); // Inline styles override everything
                }
            }
            
            computed_styles.push(ComputedStyles {
                element_name,
                element_id: element_info.id,
                element_classes: element_info.classes,
                styles: final_styles,
            });
        }
        _ => {}
    }
    
    // Recursively process children
    for child in handle.children.borrow().iter() {
        compute_styles_recursive(child, rules, computed_styles);
    }
}