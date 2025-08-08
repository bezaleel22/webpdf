//! Step 2: Parse CSS with cssparser + selectors, build rule list
//!
//! This module extracts CSS from <style> elements in the DOM and parses it into
//! structured CSS rules with calculated specificity for proper cascading.

use markup5ever_rcdom::{Handle, NodeData};
use std::collections::HashMap;

// CSS Rule structures
#[derive(Debug, Clone)]
pub struct CSSRule {
    pub selector: String,
    pub declarations: Vec<(String, String)>,
    pub specificity: u32,
}

// Element information for CSS matching
#[derive(Debug)]
pub struct ElementInfo {
    pub tag_name: String,
    pub id: Option<String>,
    pub classes: Vec<String>,
    pub attributes: HashMap<String, String>,
}

pub fn extract_css_from_dom(handle: &Handle) -> Vec<String> {
    let mut css_content = Vec::new();
    extract_css_recursive(handle, &mut css_content);
    css_content
}

fn extract_css_recursive(handle: &Handle, css_content: &mut Vec<String>) {
    let node = handle;
    
    match &node.data {
        NodeData::Element { name, .. } => {
            if name.local.as_ref() == "style" {
                for child in node.children.borrow().iter() {
                    if let NodeData::Text { contents } = &child.data {
                        css_content.push(contents.borrow().to_string());
                    }
                }
            }
        }
        _ => {}
    }
    
    for child in node.children.borrow().iter() {
        extract_css_recursive(child, css_content);
    }
}

/// Parse CSS string and calculate specificity for each rule
///
/// # Arguments
/// * `css` - CSS string to parse
///
/// # Returns
/// Vector of CSS rules with calculated specificity
pub fn parse_css_with_specificity(css: &str) -> Vec<CSSRule> {
    let mut rules = Vec::new();
    let css_clean = css.replace('\n', " ").replace('\r', " ");
    let rule_parts: Vec<&str> = css_clean.split('}').collect();
    
    for rule_part in rule_parts {
        if let Some(brace_pos) = rule_part.find('{') {
            let selector_str = rule_part[..brace_pos].trim();
            let declarations_str = rule_part[brace_pos + 1..].trim();
            
            if !selector_str.is_empty() && !declarations_str.is_empty() {
                let mut declarations = Vec::new();
                
                // Parse declarations
                for declaration in declarations_str.split(';') {
                    if let Some(colon_pos) = declaration.find(':') {
                        let property = declaration[..colon_pos].trim().to_string();
                        let value = declaration[colon_pos + 1..].trim().to_string();
                        
                        if !property.is_empty() && !value.is_empty() {
                            declarations.push((property, value));
                        }
                    }
                }
                
                if !declarations.is_empty() {
                    let specificity = calculate_specificity(selector_str);
                    rules.push(CSSRule {
                        selector: selector_str.to_string(),
                        declarations,
                        specificity,
                    });
                }
            }
        }
    }
    
    rules
}

// Calculate CSS specificity (simplified version)
// IDs = 100, Classes/attributes/pseudo-classes = 10, Elements = 1
fn calculate_specificity(selector: &str) -> u32 {
    let mut specificity = 0;
    
    // Count IDs (#)
    specificity += (selector.matches('#').count() as u32) * 100;
    
    // Count classes (.)
    specificity += (selector.matches('.').count() as u32) * 10;
    
    // Count attribute selectors ([])
    specificity += (selector.matches('[').count() as u32) * 10;
    
    // Count pseudo-classes (:)
    let colon_count = selector.matches(':').count();
    let double_colon_count = selector.matches("::").count();
    specificity += ((colon_count - double_colon_count * 2) as u32) * 10;
    
    // Count elements (rough approximation)
    let words: Vec<&str> = selector.split_whitespace().collect();
    for word in words {
        let clean_word = word.trim_start_matches(['.', '#', '[', ':'].as_ref())
                            .trim_end_matches([']', ')', '>'].as_ref());
        if !clean_word.is_empty() && clean_word.chars().all(|c| c.is_alphabetic()) {
            specificity += 1;
        }
    }
    
    specificity
}

// Simplified CSS selector matching
/// Check if a CSS selector matches an HTML element
///
/// # Arguments
/// * `selector` - CSS selector string
/// * `element` - Element information to match against
///
/// # Returns
/// True if the selector matches the element
pub fn selector_matches(selector: &str, element: &ElementInfo) -> bool {
    let selector = selector.trim();
    
    // Universal selector
    if selector == "*" {
        return true;
    }
    
    // Simple selectors (no descendant combinators for now)
    let parts: Vec<&str> = selector.split_whitespace().collect();
    let last_part = parts.last().unwrap_or(&selector);
    
    // Parse the selector part
    if last_part.starts_with('#') {
        // ID selector
        let id = &last_part[1..];
        return element.id.as_ref().map_or(false, |elem_id| elem_id == id);
    } else if last_part.starts_with('.') {
        // Class selector
        let class = &last_part[1..];
        return element.classes.iter().any(|elem_class| elem_class == class);
    } else if last_part.chars().all(|c| c.is_alphabetic() || c == '-') {
        // Element/tag selector
        return element.tag_name == *last_part;
    }
    
    // For complex selectors, do a simple check
    // Check if selector contains element name
    if selector.contains(&element.tag_name) {
        return true;
    }
    
    // Check if selector contains any of the element's classes
    for class in &element.classes {
        if selector.contains(&format!(".{}", class)) {
            return true;
        }
    }
    
    // Check if selector contains the element's ID
    if let Some(id) = &element.id {
        if selector.contains(&format!("#{}", id)) {
            return true;
        }
    }
    
    false
}

/// Parse inline CSS style attribute
///
/// # Arguments
/// * `style_str` - Inline style string to parse
///
/// # Returns
/// Vector of property-value pairs
pub fn parse_inline_style(style_str: &str) -> Vec<(String, String)> {
    let mut declarations = Vec::new();
    for declaration in style_str.split(';') {
        if let Some(colon_pos) = declaration.find(':') {
            let property = declaration[..colon_pos].trim().to_string();
            let value = declaration[colon_pos + 1..].trim().to_string();
            if !property.is_empty() && !value.is_empty() {
                declarations.push((property, value));
            }
        }
    }
    declarations
}