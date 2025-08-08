//! # CSS Cascade Engine
//!
//! This module implements the CSS cascade algorithm according to the CSS specification.
//! It handles selector matching, specificity calculation, rule ordering, and cascade resolution.

use crate::parser::{ParsedDocument, Stylesheet, CssRule, Declaration, StyleOrigin, selector_matches, ElementInfo};
use crate::utils::{WebPdfError, WebPdfResult, config::StyleConfig};
use crate::style::{ElementId, StyleContext};
use markup5ever_rcdom::{Handle, NodeData};
use std::collections::HashMap;

/// CSS cascade engine for rule ordering and specificity resolution
#[derive(Debug)]
pub struct CascadeEngine {
    /// Engine configuration
    config: StyleConfig,
    /// Specificity calculator
    specificity_calc: SpecificityCalculator,
    /// Cache for matched rules per element
    rule_cache: HashMap<ElementId, Vec<CascadedRule>>,
}

/// A CSS rule with cascade metadata
#[derive(Debug, Clone)]
pub struct CascadedRule {
    /// Original CSS rule
    pub rule: CssRule,
    /// Stylesheet origin
    pub origin: StyleOrigin,
    /// Cascade order (for rules with same specificity)
    pub order: usize,
    /// Whether this rule was applied via inheritance
    pub inherited: bool,
}

/// Result of cascade computation for all elements
#[derive(Debug)]
pub struct CascadeResult {
    /// Cascaded rules per element
    pub element_rules: HashMap<ElementId, Vec<CascadedRule>>,
    /// Inheritance relationships
    pub inheritance_map: HashMap<ElementId, Option<ElementId>>,
    /// Element information for each DOM node
    pub element_info: HashMap<ElementId, ElementInfo>,
}

/// Context for cascade operations
#[derive(Debug)]
pub struct CascadeContext<'a> {
    /// Current document being processed
    pub document: &'a ParsedDocument,
    /// Available stylesheets
    pub stylesheets: &'a [Stylesheet],
    /// Style computation context
    pub style_context: &'a StyleContext,
}

/// CSS specificity calculator
#[derive(Debug)]
pub struct SpecificityCalculator;

/// Parsed CSS specificity components
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Specificity {
    /// Inline styles (style attribute)
    pub inline: u32,
    /// ID selectors
    pub ids: u32,
    /// Classes, attributes, and pseudo-classes
    pub classes: u32,
    /// Element names and pseudo-elements
    pub elements: u32,
}

impl CascadeEngine {
    /// Create a new cascade engine
    pub fn new(config: StyleConfig) -> Self {
        Self {
            config,
            specificity_calc: SpecificityCalculator,
            rule_cache: HashMap::new(),
        }
    }

    /// Compute the CSS cascade for all elements in the document
    pub fn compute_cascade(
        &mut self,
        document: &ParsedDocument,
        stylesheets: &[Stylesheet],
        context: &StyleContext,
    ) -> WebPdfResult<CascadeResult> {
        // Clear cache for fresh computation
        self.rule_cache.clear();

        let cascade_context = CascadeContext {
            document,
            stylesheets,
            style_context: context,
        };

        // Step 1: Extract element information from DOM
        let element_info = self.extract_element_info(document)?;

        // Step 2: Build inheritance map
        let inheritance_map = self.build_inheritance_map(document)?;

        // Step 3: Match rules to elements
        let mut element_rules = HashMap::new();
        
        for (element_id, element_info_data) in &element_info {
            let matched_rules = self.match_rules_for_element(
                *element_id,
                element_info_data,
                &cascade_context,
            )?;
            
            element_rules.insert(*element_id, matched_rules);
        }

        // Step 4: Apply inheritance
        self.apply_inheritance(&mut element_rules, &inheritance_map, &element_info)?;

        // Step 5: Sort rules by cascade order
        for rules in element_rules.values_mut() {
            self.sort_rules_by_cascade_order(rules);
        }

        Ok(CascadeResult {
            element_rules,
            inheritance_map,
            element_info,
        })
    }

    /// Extract element information from the DOM tree
    fn extract_element_info(&self, document: &ParsedDocument) -> WebPdfResult<HashMap<ElementId, ElementInfo>> {
        let mut element_info = HashMap::new();
        let mut element_id = 0;

        self.extract_element_info_recursive(&document.dom.document, &mut element_info, &mut element_id)?;

        Ok(element_info)
    }

    fn extract_element_info_recursive(
        &self,
        handle: &Handle,
        element_info: &mut HashMap<ElementId, ElementInfo>,
        element_id: &mut ElementId,
    ) -> WebPdfResult<()> {
        match &handle.data {
            NodeData::Element { name, attrs, .. } => {
                let current_id = *element_id;
                *element_id += 1;

                let element_name = name.local.to_string();
                let attributes = attrs.borrow();

                let mut info = ElementInfo {
                    tag_name: element_name,
                    id: None,
                    classes: Vec::new(),
                    attributes: HashMap::new(),
                };

                // Extract attributes
                for attr in attributes.iter() {
                    let attr_name = attr.name.local.to_string();
                    let attr_value = attr.value.to_string();

                    match attr_name.as_str() {
                        "id" => info.id = Some(attr_value.clone()),
                        "class" => {
                            info.classes = attr_value
                                .split_whitespace()
                                .map(|s| s.to_string())
                                .collect();
                        }
                        _ => {}
                    }
                    info.attributes.insert(attr_name, attr_value);
                }

                element_info.insert(current_id, info);
            }
            _ => {}
        }

        // Process children
        for child in handle.children.borrow().iter() {
            self.extract_element_info_recursive(child, element_info, element_id)?;
        }

        Ok(())
    }

    /// Build inheritance map showing parent-child relationships
    fn build_inheritance_map(&self, document: &ParsedDocument) -> WebPdfResult<HashMap<ElementId, Option<ElementId>>> {
        let mut inheritance_map = HashMap::new();
        let mut element_id = 0;

        self.build_inheritance_map_recursive(
            &document.dom.document,
            None,
            &mut inheritance_map,
            &mut element_id,
        )?;

        Ok(inheritance_map)
    }

    fn build_inheritance_map_recursive(
        &self,
        handle: &Handle,
        parent_id: Option<ElementId>,
        inheritance_map: &mut HashMap<ElementId, Option<ElementId>>,
        element_id: &mut ElementId,
    ) -> WebPdfResult<()> {
        let current_id = match &handle.data {
            NodeData::Element { .. } => {
                let current = *element_id;
                *element_id += 1;
                inheritance_map.insert(current, parent_id);
                Some(current)
            }
            _ => parent_id,
        };

        // Process children
        for child in handle.children.borrow().iter() {
            self.build_inheritance_map_recursive(child, current_id, inheritance_map, element_id)?;
        }

        Ok(())
    }

    /// Match CSS rules to a specific element
    fn match_rules_for_element(
        &self,
        element_id: ElementId,
        element_info: &ElementInfo,
        context: &CascadeContext,
    ) -> WebPdfResult<Vec<CascadedRule>> {
        let mut matching_rules = Vec::new();
        let mut rule_order = 0;

        // Process stylesheets in cascade order
        for stylesheet in context.stylesheets {
            for rule in &stylesheet.rules {
                if selector_matches(&rule.selector, element_info).unwrap_or(false) {
                    let cascaded_rule = CascadedRule {
                        rule: rule.clone(),
                        origin: stylesheet.origin.clone(),
                        order: rule_order,
                        inherited: false,
                    };
                    matching_rules.push(cascaded_rule);
                    rule_order += 1;
                }
            }
        }

        // Add inline styles if present
        if let Some(inline_style) = element_info.attributes.get("style") {
            let inline_declarations = self.parse_inline_style(inline_style)?;
            if !inline_declarations.is_empty() {
                let inline_rule = CssRule {
                    selector: format!("*#{}", element_info.id.as_deref().unwrap_or("inline")),
                    declarations: inline_declarations,
                    specificity: 1000, // Inline styles have highest specificity
                };

                let cascaded_rule = CascadedRule {
                    rule: inline_rule,
                    origin: StyleOrigin::Inline,
                    order: rule_order,
                    inherited: false,
                };
                matching_rules.push(cascaded_rule);
            }
        }

        Ok(matching_rules)
    }

    /// Parse inline style attribute into declarations
    pub fn parse_inline_style(&self, style_text: &str) -> WebPdfResult<Vec<Declaration>> {
        let mut declarations = Vec::new();

        for declaration_text in style_text.split(';') {
            let declaration_text = declaration_text.trim();
            if declaration_text.is_empty() {
                continue;
            }

            if let Some(colon_pos) = declaration_text.find(':') {
                let property = declaration_text[..colon_pos].trim().to_string();
                let value = declaration_text[colon_pos + 1..].trim();

                // Check for !important
                let (value, important) = if value.ends_with("!important") {
                    (value[..value.len() - 10].trim().to_string(), true)
                } else {
                    (value.to_string(), false)
                };

                declarations.push(Declaration {
                    property,
                    value,
                    important,
                });
            }
        }

        Ok(declarations)
    }

    /// Apply CSS inheritance to cascade results
    fn apply_inheritance(
        &self,
        element_rules: &mut HashMap<ElementId, Vec<CascadedRule>>,
        inheritance_map: &HashMap<ElementId, Option<ElementId>>,
        element_info: &HashMap<ElementId, ElementInfo>,
    ) -> WebPdfResult<()> {
        // Create a sorted list of elements for dependency resolution
        let mut elements: Vec<ElementId> = element_rules.keys().cloned().collect();
        elements.sort();

        for element_id in elements {
            if let Some(parent_id) = inheritance_map.get(&element_id).and_then(|p| *p) {
                // Find inheritable properties from parent
                if let Some(parent_rules) = element_rules.get(&parent_id) {
                    let inherited_rules = self.extract_inheritable_rules(parent_rules);
                    
                    // Add inherited rules to current element (with lower priority)
                    if let Some(current_rules) = element_rules.get_mut(&element_id) {
                        for mut inherited_rule in inherited_rules {
                            inherited_rule.inherited = true;
                            // Inherited rules get lower priority in cascade order
                            inherited_rule.order += 10000;
                            current_rules.push(inherited_rule);
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Extract rules that should be inherited by child elements
    fn extract_inheritable_rules(&self, rules: &[CascadedRule]) -> Vec<CascadedRule> {
        let mut inheritable_rules = Vec::new();

        for rule in rules {
            let mut inherited_declarations = Vec::new();

            for declaration in &rule.rule.declarations {
                if self.is_inheritable_property(&declaration.property) {
                    inherited_declarations.push(declaration.clone());
                }
            }

            if !inherited_declarations.is_empty() {
                let mut inherited_rule = rule.clone();
                inherited_rule.rule.declarations = inherited_declarations;
                inheritable_rules.push(inherited_rule);
            }
        }

        inheritable_rules
    }

    /// Check if a CSS property is inheritable
    pub fn is_inheritable_property(&self, property: &str) -> bool {
        // Common inheritable CSS properties
        matches!(
            property,
            "color" | "font-family" | "font-size" | "font-style" | "font-weight" |
            "line-height" | "text-align" | "text-indent" | "text-transform" |
            "white-space" | "word-spacing" | "letter-spacing" | "visibility" |
            "cursor" | "quotes" | "direction" | "writing-mode"
        )
    }

    /// Sort rules by CSS cascade order
    fn sort_rules_by_cascade_order(&self, rules: &mut [CascadedRule]) {
        rules.sort_by(|a, b| {
            // 1. Compare by origin (user-agent < user < author < inline)
            let origin_order = |origin: &StyleOrigin| match origin {
                StyleOrigin::UserAgent => 0,
                StyleOrigin::User => 1,
                StyleOrigin::Author => 2,
                StyleOrigin::Inline => 3,
            };

            match origin_order(&a.origin).cmp(&origin_order(&b.origin)) {
                std::cmp::Ordering::Equal => {
                    // 2. Compare by specificity
                    match a.rule.specificity.cmp(&b.rule.specificity) {
                        std::cmp::Ordering::Equal => {
                            // 3. Compare by source order
                            a.order.cmp(&b.order)
                        }
                        other => other,
                    }
                }
                other => other,
            }
        });
    }

    /// Clear the rule matching cache
    pub fn clear_cache(&mut self) {
        self.rule_cache.clear();
    }
}

impl SpecificityCalculator {
    /// Calculate CSS specificity for a selector
    pub fn calculate_specificity(&self, selector: &str) -> Specificity {
        let mut specificity = Specificity {
            inline: 0,
            ids: 0,
            classes: 0,
            elements: 0,
        };

        // Count IDs
        specificity.ids = selector.matches('#').count() as u32;

        // Count classes, attributes, and pseudo-classes
        specificity.classes += selector.matches('.').count() as u32;
        specificity.classes += selector.matches('[').count() as u32;

        // Count pseudo-classes (but not pseudo-elements)
        let colon_count = selector.matches(':').count();
        let double_colon_count = selector.matches("::").count();
        specificity.classes += (colon_count - double_colon_count * 2) as u32;

        // Count element names and pseudo-elements
        let words: Vec<&str> = selector.split_whitespace().collect();
        for word in words {
            // For combined selectors like "div.class#id", extract element part
            let mut element_part = word;
            
            // Find the first non-element character (., #, [, :)
            let mut element_end = word.len();
            for (i, c) in word.char_indices() {
                if c == '.' || c == '#' || c == '[' || c == ':' {
                    element_end = i;
                    break;
                }
            }
            
            if element_end > 0 {
                element_part = &word[..element_end];
                
                // Check if it's a valid element name
                if !element_part.is_empty() &&
                   element_part.chars().all(|c| c.is_alphabetic() || c == '-') &&
                   !element_part.starts_with(':') {
                    specificity.elements += 1;
                }
            }
        }

        // Count pseudo-elements
        specificity.elements += double_colon_count as u32;

        specificity
    }

    /// Convert specificity to a single number for easy comparison
    pub fn specificity_to_number(&self, specificity: &Specificity) -> u32 {
        (specificity.inline * 1000000) +
        (specificity.ids * 10000) +
        (specificity.classes * 100) +
        specificity.elements
    }
}

impl CascadeResult {
    /// Get cascaded rules for a specific element
    pub fn rules_for_element(&self, element_id: ElementId) -> Option<&Vec<CascadedRule>> {
        self.element_rules.get(&element_id)
    }

    /// Get parent element ID for inheritance
    pub fn parent_element(&self, element_id: ElementId) -> Option<ElementId> {
        self.inheritance_map.get(&element_id).and_then(|p| *p)
    }

    /// Get element information
    pub fn element_info(&self, element_id: ElementId) -> Option<&ElementInfo> {
        self.element_info.get(&element_id)
    }

    /// Get all elements in cascade order
    pub fn elements_in_cascade_order(&self) -> Vec<ElementId> {
        let mut elements: Vec<ElementId> = self.element_rules.keys().cloned().collect();
        elements.sort();
        elements
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{Stylesheet, CssRule, Declaration};

    #[test]
    fn test_specificity_calculation() {
        let calc = SpecificityCalculator;
        
        let spec = calc.calculate_specificity("div");
        assert_eq!(spec.elements, 1);
        assert_eq!(spec.classes, 0);
        assert_eq!(spec.ids, 0);
        
        let spec = calc.calculate_specificity(".class");
        assert_eq!(spec.classes, 1);
        
        let spec = calc.calculate_specificity("#id");
        assert_eq!(spec.ids, 1);
        
        let spec = calc.calculate_specificity("div.class#id");
        assert_eq!(spec.elements, 1);
        assert_eq!(spec.classes, 1);
        assert_eq!(spec.ids, 1);
    }

    #[test]
    fn test_inheritable_properties() {
        let config = StyleConfig::default();
        let engine = CascadeEngine::new(config);
        
        assert!(engine.is_inheritable_property("color"));
        assert!(engine.is_inheritable_property("font-family"));
        assert!(!engine.is_inheritable_property("margin"));
        assert!(!engine.is_inheritable_property("padding"));
    }

    #[test]
    fn test_inline_style_parsing() {
        let config = StyleConfig::default();
        let engine = CascadeEngine::new(config);
        
        let declarations = engine.parse_inline_style("color: red; font-size: 16px").unwrap();
        assert_eq!(declarations.len(), 2);
        assert_eq!(declarations[0].property, "color");
        assert_eq!(declarations[0].value, "red");
        assert_eq!(declarations[1].property, "font-size");
        assert_eq!(declarations[1].value, "16px");
    }
}