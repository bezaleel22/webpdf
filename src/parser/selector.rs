//! # CSS Selector Matching Implementation
//! 
//! This module provides CSS selector matching functionality for the WebPDF parser.
//! It handles ID, class, type, and compound selectors with performance optimization
//! and comprehensive error handling.

use crate::utils::{WebPdfResult, config::ParserConfig, diagnostics::Metrics};
use super::error::SelectorError;
use std::collections::HashMap;

/// Element information for CSS selector matching
#[derive(Debug, Clone)]
pub struct ElementInfo {
    /// HTML tag name (e.g., "div", "p")
    pub tag_name: String,
    /// Element ID attribute
    pub id: Option<String>,
    /// Element class list
    pub classes: Vec<String>,
    /// All element attributes
    pub attributes: HashMap<String, String>,
}

/// CSS selector matching engine
pub struct SelectorMatcher {
    /// Configuration for selector matching
    config: ParserConfig,
    /// Performance metrics
    metrics: Option<Metrics>,
    /// Cache for repeated selector matching
    cache: HashMap<String, bool>,
}

/// CSS selector types supported by the matcher
#[derive(Debug, Clone, PartialEq)]
pub enum SelectorType {
    /// Universal selector (*)
    Universal,
    /// Type selector (div, p, etc.)
    Type(String),
    /// ID selector (#id)
    Id(String),
    /// Class selector (.class)
    Class(String),
    /// Compound selector (div.class, #id.class, etc.)
    Compound(Vec<SelectorType>),
    /// Descendant selector (div p)
    Descendant(Box<SelectorType>, Box<SelectorType>),
}

impl SelectorMatcher {
    /// Create a new selector matcher with configuration
    pub fn new(config: ParserConfig) -> Self {
        Self {
            config,
            metrics: Some(Metrics::new()),
            cache: HashMap::new(),
        }
    }

    /// Check if a CSS selector matches an element
    pub fn matches(&mut self, selector: &str, element: &ElementInfo) -> WebPdfResult<bool> {
        if let Some(metrics) = &mut self.metrics {
            metrics.increment("selector_matches_called");
        }

        // Check cache first
        let cache_key = format!("{}:{}", selector, element.tag_name);
        if let Some(&cached_result) = self.cache.get(&cache_key) {
            if let Some(metrics) = &mut self.metrics {
                metrics.increment("selector_cache_hits");
            }
            return Ok(cached_result);
        }

        let selector = selector.trim();
        if selector.is_empty() {
            return Err(SelectorError::InvalidSelector {
                selector: selector.to_string(),
                reason: "Empty selector".to_string(),
            }.into());
        }

        let result = self.matches_internal(selector, element)?;
        
        // Cache the result
        self.cache.insert(cache_key, result);
        
        if let Some(metrics) = &mut self.metrics {
            metrics.increment("selector_matches_computed");
        }

        Ok(result)
    }

    /// Internal selector matching implementation
    fn matches_internal(&self, selector: &str, element: &ElementInfo) -> WebPdfResult<bool> {
        // Handle compound selectors first
        if selector.contains(' ') {
            return self.matches_descendant_selector(selector, element);
        }

        // Parse single selector
        let parsed = self.parse_selector(selector)?;
        self.matches_parsed_selector(&parsed, element)
    }

    /// Parse a CSS selector string into SelectorType
    fn parse_selector(&self, selector: &str) -> WebPdfResult<SelectorType> {
        let selector = selector.trim();
        
        if selector == "*" {
            return Ok(SelectorType::Universal);
        }

        if selector.starts_with('#') {
            if selector.len() < 2 {
                return Err(SelectorError::InvalidSelector {
                    selector: selector.to_string(),
                    reason: "ID selector missing identifier".to_string(),
                }.into());
            }
            return Ok(SelectorType::Id(selector[1..].to_string()));
        }

        if selector.starts_with('.') {
            if selector.len() < 2 {
                return Err(SelectorError::InvalidSelector {
                    selector: selector.to_string(),
                    reason: "Class selector missing identifier".to_string(),
                }.into());
            }
            return Ok(SelectorType::Class(selector[1..].to_string()));
        }

        // Check for compound selectors (e.g., div.class, #id.class)
        if selector.contains('.') || selector.contains('#') {
            return self.parse_compound_selector(selector);
        }

        // Simple type selector
        if selector.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
            Ok(SelectorType::Type(selector.to_string()))
        } else {
            Err(SelectorError::InvalidSelector {
                selector: selector.to_string(),
                reason: "Invalid characters in selector".to_string(),
            }.into())
        }
    }

    /// Parse compound selectors like "div.content" or "div#main"
    fn parse_compound_selector(&self, selector: &str) -> WebPdfResult<SelectorType> {
        let mut parts = Vec::new();
        let mut current = String::new();
        let mut chars = selector.chars().peekable();

        while let Some(ch) = chars.next() {
            match ch {
                '.' => {
                    if !current.is_empty() {
                        parts.push(SelectorType::Type(current.clone()));
                        current.clear();
                    }
                    // Collect class name
                    while let Some(&next_ch) = chars.peek() {
                        if next_ch.is_alphanumeric() || next_ch == '-' || next_ch == '_' {
                            current.push(chars.next().unwrap());
                        } else {
                            break;
                        }
                    }
                    if !current.is_empty() {
                        parts.push(SelectorType::Class(current.clone()));
                        current.clear();
                    }
                }
                '#' => {
                    if !current.is_empty() {
                        parts.push(SelectorType::Type(current.clone()));
                        current.clear();
                    }
                    // Collect ID
                    while let Some(&next_ch) = chars.peek() {
                        if next_ch.is_alphanumeric() || next_ch == '-' || next_ch == '_' {
                            current.push(chars.next().unwrap());
                        } else {
                            break;
                        }
                    }
                    if !current.is_empty() {
                        parts.push(SelectorType::Id(current.clone()));
                        current.clear();
                    }
                }
                _ => {
                    current.push(ch);
                }
            }
        }

        if !current.is_empty() {
            parts.push(SelectorType::Type(current));
        }

        if parts.is_empty() {
            return Err(SelectorError::InvalidSelector {
                selector: selector.to_string(),
                reason: "No valid selector parts found".to_string(),
            }.into());
        }

        Ok(SelectorType::Compound(parts))
    }

    /// Match descendant selectors like "div p"
    fn matches_descendant_selector(&self, selector: &str, element: &ElementInfo) -> WebPdfResult<bool> {
        let parts: Vec<&str> = selector.split_whitespace().collect();
        if parts.len() < 2 {
            return self.matches_internal(parts[0], element);
        }

        // For now, just match the last part (direct element)
        // Full descendant matching would require DOM tree traversal
        self.matches_internal(parts.last().unwrap(), element)
    }

    /// Match a parsed selector against an element
    fn matches_parsed_selector(&self, selector: &SelectorType, element: &ElementInfo) -> WebPdfResult<bool> {
        match selector {
            SelectorType::Universal => Ok(true),
            
            SelectorType::Type(tag) => {
                Ok(element.tag_name.eq_ignore_ascii_case(tag))
            }
            
            SelectorType::Id(id) => {
                Ok(element.id.as_ref().map_or(false, |el_id| el_id == id))
            }
            
            SelectorType::Class(class) => {
                Ok(element.classes.contains(class))
            }
            
            SelectorType::Compound(parts) => {
                for part in parts {
                    if !self.matches_parsed_selector(part, element)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            
            SelectorType::Descendant(ancestor, descendant) => {
                // For now, just match the descendant part
                // Full implementation would require DOM tree context
                self.matches_parsed_selector(descendant, element)
            }
        }
    }

    /// Get cache statistics
    pub fn get_cache_stats(&self) -> (usize, usize) {
        let total_requests = self.metrics.as_ref()
            .map(|m| m.get_counter("selector_matches_called"))
            .unwrap_or(0) as usize;
        let cache_hits = self.metrics.as_ref()
            .map(|m| m.get_counter("selector_cache_hits"))
            .unwrap_or(0) as usize;
        
        (cache_hits, total_requests)
    }

    /// Clear the selector cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
        if let Some(metrics) = &mut self.metrics {
            metrics.increment("selector_cache_cleared");
        }
    }

    /// Get performance metrics
    pub fn get_metrics(&self) -> Option<&Metrics> {
        self.metrics.as_ref()
    }
}

impl ElementInfo {
    /// Create element info from HTML element attributes
    pub fn new(tag_name: String) -> Self {
        Self {
            tag_name,
            id: None,
            classes: Vec::new(),
            attributes: HashMap::new(),
        }
    }

    /// Set element ID
    pub fn with_id(mut self, id: String) -> Self {
        self.id = Some(id);
        self
    }

    /// Add a CSS class
    pub fn with_class(mut self, class: String) -> Self {
        self.classes.push(class);
        self
    }

    /// Add multiple CSS classes
    pub fn with_classes(mut self, classes: Vec<String>) -> Self {
        self.classes.extend(classes);
        self
    }

    /// Set an attribute
    pub fn with_attribute(mut self, name: String, value: String) -> Self {
        self.attributes.insert(name, value);
        self
    }

    /// Check if element has a specific class
    pub fn has_class(&self, class: &str) -> bool {
        self.classes.iter().any(|c| c == class)
    }

    /// Get attribute value
    pub fn get_attribute(&self, name: &str) -> Option<&String> {
        self.attributes.get(name)
    }
}

/// Convenience function for quick selector matching
pub fn selector_matches(selector: &str, element: &ElementInfo) -> WebPdfResult<bool> {
    let mut matcher = SelectorMatcher::new(ParserConfig::default());
    matcher.matches(selector, element)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_type_selector() {
        let element = ElementInfo::new("div".to_string());
        assert!(selector_matches("div", &element).unwrap());
        assert!(!selector_matches("p", &element).unwrap());
    }

    #[test]
    fn test_id_selector() {
        let element = ElementInfo::new("div".to_string())
            .with_id("main".to_string());
        assert!(selector_matches("#main", &element).unwrap());
        assert!(!selector_matches("#other", &element).unwrap());
    }

    #[test]
    fn test_class_selector() {
        let element = ElementInfo::new("div".to_string())
            .with_class("content".to_string());
        assert!(selector_matches(".content", &element).unwrap());
        assert!(!selector_matches(".other", &element).unwrap());
    }

    #[test]
    fn test_compound_selector() {
        let element = ElementInfo::new("div".to_string())
            .with_id("main".to_string())
            .with_class("content".to_string());
        assert!(selector_matches("div.content", &element).unwrap());
        assert!(selector_matches("div#main", &element).unwrap());
        assert!(!selector_matches("p.content", &element).unwrap());
    }

    #[test]
    fn test_universal_selector() {
        let element = ElementInfo::new("div".to_string());
        assert!(selector_matches("*", &element).unwrap());
    }
}