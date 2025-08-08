//! # Parser Module - Phase 2 Implementation
//! 
//! This module provides unified parsing capabilities for HTML and CSS content
//! according to the WebPDF browser engine architecture. It integrates error
//! handling, configuration management, and performance monitoring.
//! 
//! ## Architecture
//! 
//! The parser module follows a modular design:
//! - [`HtmlParser`] - HTML document parsing with DOM tree construction
//! - [`CssParser`] - CSS stylesheet parsing with rule processing
//! - [`ParsedDocument`] - Unified document representation
//! - [`Stylesheet`] - CSS rule container with origin tracking
//! 
//! ## Usage
//! 
//! ```rust
//! use webpdf::parser::{HtmlParser, CssParser, ParserConfig};
//! 
//! let config = ParserConfig::default();
//! let mut html_parser = HtmlParser::new(config.clone());
//! let mut css_parser = CssParser::new(config);
//! 
//! let document = html_parser.parse_document(html_content)?;
//! let stylesheet = css_parser.parse_stylesheet(css_content)?;
//! ```

pub mod html;
pub mod css;
pub mod selector;
pub mod error;

use crate::utils::{WebPdfError, WebPdfResult};
pub use crate::utils::config::ParserConfig;
use markup5ever_rcdom::RcDom;
use std::collections::HashMap;

// Re-export parser implementations
pub use html::HtmlParser;
pub use css::CssParser;
pub use selector::{SelectorMatcher, ElementInfo, selector_matches};
pub use error::{ParseError, HtmlError, CssError, SelectorError, ConfigurationError, ParseErrorWithContext, RecoveryStrategy};

/// Represents the origin of a CSS stylesheet
#[derive(Debug, Clone, PartialEq)]
pub enum StyleOrigin {
    /// User agent stylesheet (browser defaults)
    UserAgent,
    /// Author stylesheet (document styles)
    Author,
    /// User stylesheet (user preferences)
    User,
    /// Inline styles
    Inline,
}

/// A parsed CSS stylesheet with metadata
#[derive(Debug, Clone)]
pub struct Stylesheet {
    /// CSS rules in this stylesheet
    pub rules: Vec<CssRule>,
    /// Origin of this stylesheet
    pub origin: StyleOrigin,
    /// Source URL or identifier (optional)
    pub source: Option<String>,
}

/// A single CSS rule with selector and declarations
#[derive(Debug, Clone)]
pub struct CssRule {
    /// CSS selector string
    pub selector: String,
    /// Property-value declarations
    pub declarations: Vec<Declaration>,
    /// Calculated specificity for cascade ordering
    pub specificity: u32,
}

/// A CSS property-value declaration
#[derive(Debug, Clone)]
pub struct Declaration {
    /// Property name (e.g., "color", "font-size")
    pub property: String,
    /// Property value (e.g., "red", "16px")
    pub value: String,
    /// Whether the declaration is marked !important
    pub important: bool,
}

/// Document metadata extracted during parsing
#[derive(Debug, Clone)]
pub struct DocumentMetadata {
    /// Document title from <title> tag
    pub title: Option<String>,
    /// Character encoding
    pub encoding: Option<String>,
    /// Document language
    pub language: Option<String>,
    /// Viewport meta tag content
    pub viewport: Option<String>,
    /// Parsing statistics
    pub stats: ParsingStats,
}

/// Statistics collected during parsing operations
#[derive(Debug, Clone)]
pub struct ParsingStats {
    /// Time taken for HTML parsing in milliseconds
    pub html_parse_time_ms: u64,
    /// Time taken for CSS parsing in milliseconds
    pub css_parse_time_ms: u64,
    /// Number of DOM nodes created
    pub dom_node_count: usize,
    /// Number of CSS rules parsed
    pub css_rule_count: usize,
    /// Number of parsing errors encountered
    pub error_count: usize,
}

/// Complete parsed document with DOM and stylesheets
pub struct ParsedDocument {
    /// DOM tree representation
    pub dom: RcDom,
    /// Associated stylesheets
    pub stylesheets: Vec<Stylesheet>,
    /// Document metadata
    pub metadata: DocumentMetadata,
}

// Manual Debug implementation since RcDom doesn't implement Debug
impl std::fmt::Debug for ParsedDocument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ParsedDocument")
            .field("stylesheets", &self.stylesheets)
            .field("metadata", &self.metadata)
            .field("dom", &"<RcDom>")
            .finish()
    }
}


/// Document fragment for partial parsing
#[derive(Debug)]
pub struct DocumentFragment {
    /// Fragment DOM nodes
    pub nodes: Vec<markup5ever_rcdom::Handle>,
    /// Associated inline styles
    pub inline_styles: HashMap<String, Vec<Declaration>>,
}


/// Performance metrics for parser operations
#[derive(Debug, Default)]
pub struct ParserMetrics {
    /// Total documents parsed
    pub documents_parsed: u64,
    /// Total parsing time in milliseconds
    pub total_parse_time_ms: u64,
    /// Average parsing time per document
    pub avg_parse_time_ms: f64,
    /// Peak memory usage during parsing
    pub peak_memory_usage: usize,
}

impl Default for DocumentMetadata {
    fn default() -> Self {
        Self {
            title: None,
            encoding: None,
            language: None,
            viewport: None,
            stats: ParsingStats::default(),
        }
    }
}

impl Default for ParsingStats {
    fn default() -> Self {
        Self {
            html_parse_time_ms: 0,
            css_parse_time_ms: 0,
            dom_node_count: 0,
            css_rule_count: 0,
            error_count: 0,
        }
    }
}

impl Declaration {
    /// Create a new CSS declaration
    pub fn new(property: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            property: property.into(),
            value: value.into(),
            important: false,
        }
    }

    /// Create a new CSS declaration marked as !important
    pub fn important(property: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            property: property.into(),
            value: value.into(),
            important: true,
        }
    }
}

impl CssRule {
    /// Create a new CSS rule
    pub fn new(selector: impl Into<String>, declarations: Vec<Declaration>) -> Self {
        let selector_str = selector.into();
        let specificity = calculate_specificity(&selector_str);
        
        Self {
            selector: selector_str,
            declarations,
            specificity,
        }
    }
}

impl Stylesheet {
    /// Create a new stylesheet
    pub fn new(origin: StyleOrigin) -> Self {
        Self {
            rules: Vec::new(),
            origin,
            source: None,
        }
    }

    /// Create a stylesheet with source information
    pub fn with_source(origin: StyleOrigin, source: impl Into<String>) -> Self {
        Self {
            rules: Vec::new(),
            origin,
            source: Some(source.into()),
        }
    }

    /// Add a CSS rule to this stylesheet
    pub fn add_rule(&mut self, rule: CssRule) {
        self.rules.push(rule);
    }

    /// Get rules sorted by specificity (ascending)
    pub fn rules_by_specificity(&self) -> Vec<&CssRule> {
        let mut rules: Vec<&CssRule> = self.rules.iter().collect();
        rules.sort_by_key(|rule| rule.specificity);
        rules
    }
}

impl ParsedDocument {
    /// Create a new parsed document
    pub fn new(dom: RcDom) -> Self {
        Self {
            dom,
            stylesheets: Vec::new(),
            metadata: DocumentMetadata::default(),
        }
    }

    /// Add a stylesheet to this document
    pub fn add_stylesheet(&mut self, stylesheet: Stylesheet) {
        self.stylesheets.push(stylesheet);
    }

    /// Get all CSS rules from all stylesheets, sorted by cascade order
    pub fn all_rules(&self) -> Vec<&CssRule> {
        let mut rules = Vec::new();
        
        // Collect rules in cascade order: user-agent, user, author, inline
        for origin in [StyleOrigin::UserAgent, StyleOrigin::User, StyleOrigin::Author, StyleOrigin::Inline] {
            for stylesheet in &self.stylesheets {
                if stylesheet.origin == origin {
                    for rule in &stylesheet.rules {
                        rules.push(rule);
                    }
                }
            }
        }
        
        // Sort by specificity within each origin
        rules.sort_by_key(|rule| rule.specificity);
        rules
    }
}

/// Calculate CSS specificity according to CSS specification
/// Returns specificity as a single number for easy comparison
pub fn calculate_specificity(selector: &str) -> u32 {
    let mut specificity = 0;
    
    // Count IDs (0x100 = 256)
    specificity += (selector.matches('#').count() as u32) * 0x100;
    
    // Count classes, attributes, and pseudo-classes (0x10 = 16)
    specificity += (selector.matches('.').count() as u32) * 0x10;
    specificity += (selector.matches('[').count() as u32) * 0x10;
    
    // Count pseudo-classes (but not pseudo-elements)
    let colon_count = selector.matches(':').count();
    let double_colon_count = selector.matches("::").count();
    specificity += ((colon_count - double_colon_count * 2) as u32) * 0x10;
    
    // Count element names and pseudo-elements (0x1)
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
                specificity += 1;
            }
        }
    }
    
    // Count pseudo-elements (::)
    specificity += double_colon_count as u32;
    
    specificity
}

impl ParserMetrics {
    /// Update metrics after parsing a document
    pub fn record_parse(&mut self, parse_time_ms: u64) {
        self.documents_parsed += 1;
        self.total_parse_time_ms += parse_time_ms;
        self.avg_parse_time_ms = self.total_parse_time_ms as f64 / self.documents_parsed as f64;
    }

    /// Reset all metrics
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_specificity_calculation() {
        assert_eq!(calculate_specificity("div"), 1);
        assert_eq!(calculate_specificity(".class"), 16);
        assert_eq!(calculate_specificity("#id"), 256);
        assert_eq!(calculate_specificity("div.class#id"), 273); // 256 + 16 + 1
        assert_eq!(calculate_specificity("div:hover"), 17); // 16 + 1
        assert_eq!(calculate_specificity("div::before"), 2); // 1 + 1
    }

    #[test]
    fn test_declaration_creation() {
        let decl = Declaration::new("color", "red");
        assert_eq!(decl.property, "color");
        assert_eq!(decl.value, "red");
        assert!(!decl.important);

        let important_decl = Declaration::important("font-size", "16px");
        assert!(important_decl.important);
    }

    #[test]
    fn test_stylesheet_rule_ordering() {
        let mut stylesheet = Stylesheet::new(StyleOrigin::Author);
        
        stylesheet.add_rule(CssRule::new("div", vec![])); // specificity: 1
        stylesheet.add_rule(CssRule::new(".class", vec![])); // specificity: 16
        stylesheet.add_rule(CssRule::new("#id", vec![])); // specificity: 256
        
        let rules = stylesheet.rules_by_specificity();
        assert_eq!(rules[0].specificity, 1);
        assert_eq!(rules[1].specificity, 16);
        assert_eq!(rules[2].specificity, 256);
    }

    #[test]
    fn test_parser_metrics() {
        let mut metrics = ParserMetrics::default();
        
        metrics.record_parse(100);
        assert_eq!(metrics.documents_parsed, 1);
        assert_eq!(metrics.total_parse_time_ms, 100);
        assert_eq!(metrics.avg_parse_time_ms, 100.0);
        
        metrics.record_parse(200);
        assert_eq!(metrics.documents_parsed, 2);
        assert_eq!(metrics.total_parse_time_ms, 300);
        assert_eq!(metrics.avg_parse_time_ms, 150.0);
    }
}