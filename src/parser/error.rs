//! # Parser-Specific Error Types
//!
//! This module defines error types specific to HTML and CSS parsing operations.
//! These errors provide detailed context for debugging and error recovery.

use crate::utils::WebPdfError;
use thiserror::Error;

/// Parser-specific error types
#[derive(Error, Debug, Clone)]
pub enum ParseError {
    /// HTML parsing errors
    #[error("HTML parse error: {0}")]
    Html(#[from] HtmlError),
    /// CSS parsing errors
    #[error("CSS parse error: {0}")]
    Css(#[from] CssError),
    /// Selector matching errors
    #[error("Selector error: {0}")]
    Selector(#[from] SelectorError),
    /// General parser configuration errors
    #[error("Configuration error: {0}")]
    Configuration(#[from] ConfigurationError),
}

/// HTML parsing specific errors
#[derive(Error, Debug, Clone)]
pub enum HtmlError {
    /// Invalid HTML structure
    #[error("Invalid HTML structure{}: {message}", match (.line, .column) { (Some(l), Some(c)) => format!(" at {}:{}", l, c), _ => String::new() })]
    InvalidStructure {
        line: Option<usize>,
        column: Option<usize>,
        message: String,
    },
    /// Missing required elements
    #[error("Missing required element '{element}' in context: {context}")]
    MissingElement {
        element: String,
        context: String,
    },
    /// Document size exceeded
    #[error("Document size {actual} exceeds limit of {limit}")]
    SizeExceeded {
        actual: usize,
        limit: usize,
    },
    /// Encoding issues
    #[error("Encoding error ({encoding}): {message}")]
    EncodingError {
        encoding: String,
        message: String,
    },
    /// Malformed attributes
    #[error("Invalid attribute '{attribute}={value}' on element '{element}': {reason}")]
    InvalidAttribute {
        element: String,
        attribute: String,
        value: String,
        reason: String,
    },
}

/// CSS parsing specific errors
#[derive(Error, Debug, Clone)]
pub enum CssError {
    /// Invalid CSS syntax
    #[error("Invalid CSS syntax{}: {message}", match (.line, .column) { (Some(l), Some(c)) => format!(" at {}:{}", l, c), _ => String::new() })]
    InvalidSyntax {
        line: Option<usize>,
        column: Option<usize>,
        message: String,
    },
    /// Unsupported CSS property
    #[error("Unsupported CSS property '{property}' with value '{value}'")]
    UnsupportedProperty {
        property: String,
        value: String,
    },
    /// Invalid property value
    #[error("Invalid value '{value}' for property '{property}', expected: {expected}")]
    InvalidValue {
        property: String,
        value: String,
        expected: String,
    },
    /// CSS rule limit exceeded
    #[error("CSS rule count {actual} exceeds limit of {limit}")]
    RuleLimitExceeded {
        actual: usize,
        limit: usize,
    },
    /// Malformed selector
    #[error("Invalid CSS selector '{selector}': {reason}")]
    InvalidSelector {
        selector: String,
        reason: String,
    },
    /// Media query parsing error
    #[error("Media query error in '{query}': {message}")]
    MediaQueryError {
        query: String,
        message: String,
    },
}

/// CSS selector matching errors
#[derive(Error, Debug, Clone)]
pub enum SelectorError {
    /// Invalid selector syntax
    #[error("Invalid selector '{selector}': {reason}")]
    InvalidSelector {
        selector: String,
        reason: String,
    },
    /// Unsupported selector type
    #[error("Unsupported selector type '{selector_type}' in '{selector}'")]
    UnsupportedSelector {
        selector: String,
        selector_type: String,
    },
    /// Selector complexity exceeded
    #[error("Selector '{selector}' complexity {complexity} exceeds limit of {limit}")]
    ComplexityExceeded {
        selector: String,
        complexity: usize,
        limit: usize,
    },
}

/// Parser configuration errors
#[derive(Error, Debug, Clone)]
pub enum ConfigurationError {
    /// Invalid configuration value
    #[error("Invalid configuration value '{value}' for field '{field}': {reason}")]
    InvalidValue {
        field: String,
        value: String,
        reason: String,
    },
    /// Missing required configuration
    #[error("Missing required configuration field: {field}")]
    MissingConfiguration {
        field: String,
    },
    /// Configuration conflict
    #[error("Configuration conflict between '{field1}' and '{field2}': {reason}")]
    Conflict {
        field1: String,
        field2: String,
        reason: String,
    },
}

/// Parsing context for better error reporting
#[derive(Debug, Clone)]
pub struct ParseContext {
    /// Source of the content being parsed
    pub source: String,
    /// Current line number (1-based)
    pub line: Option<usize>,
    /// Current column number (1-based)
    pub column: Option<usize>,
    /// Surrounding context for debugging
    pub context: Option<String>,
}

/// Enhanced parse error with context
#[derive(Debug, Clone)]
pub struct ParseErrorWithContext {
    /// The actual parse error
    pub error: ParseError,
    /// Context information
    pub context: ParseContext,
    /// Recovery suggestions
    pub recovery_hint: Option<String>,
}

/// Error recovery strategies
#[derive(Debug, Clone, PartialEq)]
pub enum RecoveryStrategy {
    /// Skip the problematic element and continue
    Skip,
    /// Use default values and continue
    UseDefaults,
    /// Attempt to fix common issues
    AutoFix,
    /// Stop parsing immediately
    Abort,
}

/// Enhanced parse error with context
// Conversion from parser errors to WebPdfError
impl From<ParseError> for WebPdfError {
    fn from(error: ParseError) -> Self {
        match error {
            ParseError::Html(html_err) => match html_err {
                HtmlError::InvalidStructure { line, column, message } => WebPdfError::HtmlParseError {
                    message,
                    line: line.unwrap_or(0),
                    column: column.unwrap_or(0),
                },
                _ => WebPdfError::HtmlParseError {
                    message: html_err.to_string(),
                    line: 0,
                    column: 0,
                },
            },
            ParseError::Css(css_err) => match css_err {
                CssError::InvalidSyntax { line, column, message } => WebPdfError::CssParseError {
                    message,
                    line: line.unwrap_or(0),
                    column: column.unwrap_or(0),
                    property: None,
                },
                CssError::InvalidValue { property, value, expected } => WebPdfError::CssParseError {
                    message: format!("Invalid value '{}' for property '{}', expected: {}", value, property, expected),
                    line: 0,
                    column: 0,
                    property: Some(property),
                },
                _ => WebPdfError::CssParseError {
                    message: css_err.to_string(),
                    line: 0,
                    column: 0,
                    property: None,
                },
            },
            ParseError::Selector(sel_err) => WebPdfError::ValidationError {
                field: "selector".to_string(),
                message: sel_err.to_string(),
            },
            ParseError::Configuration(config_err) => WebPdfError::ValidationError {
                field: "parser_config".to_string(),
                message: config_err.to_string(),
            },
        }
    }
}

impl From<HtmlError> for WebPdfError {
    fn from(error: HtmlError) -> Self {
        match error {
            HtmlError::InvalidStructure { line, column, message } => WebPdfError::HtmlParseError {
                message,
                line: line.unwrap_or(0),
                column: column.unwrap_or(0),
            },
            _ => WebPdfError::HtmlParseError {
                message: error.to_string(),
                line: 0,
                column: 0,
            },
        }
    }
}

impl From<CssError> for WebPdfError {
    fn from(error: CssError) -> Self {
        match error {
            CssError::InvalidSyntax { line, column, message } => WebPdfError::CssParseError {
                message,
                line: line.unwrap_or(0),
                column: column.unwrap_or(0),
                property: None,
            },
            CssError::InvalidValue { property, value, expected } => WebPdfError::CssParseError {
                message: format!("Invalid value '{}' for property '{}', expected: {}", value, property, expected),
                line: 0,
                column: 0,
                property: Some(property),
            },
            _ => WebPdfError::CssParseError {
                message: error.to_string(),
                line: 0,
                column: 0,
                property: None,
            },
        }
    }
}

impl From<SelectorError> for WebPdfError {
    fn from(error: SelectorError) -> Self {
        WebPdfError::ValidationError {
            field: "selector".to_string(),
            message: error.to_string(),
        }
    }
}

impl From<ConfigurationError> for WebPdfError {
    fn from(error: ConfigurationError) -> Self {
        WebPdfError::ValidationError {
            field: "parser_config".to_string(),
            message: error.to_string(),
        }
    }
}

impl ParseContext {
    /// Create a new parse context
    pub fn new(source: String) -> Self {
        Self {
            source,
            line: None,
            column: None,
            context: None,
        }
    }

    /// Set line and column information
    pub fn with_position(mut self, line: usize, column: usize) -> Self {
        self.line = Some(line);
        self.column = Some(column);
        self
    }

    /// Add surrounding context
    pub fn with_context(mut self, context: String) -> Self {
        self.context = Some(context);
        self
    }
}

impl ParseErrorWithContext {
    /// Create a new parse error with context
    pub fn new(error: ParseError, context: ParseContext) -> Self {
        Self {
            error,
            context,
            recovery_hint: None,
        }
    }

    /// Add a recovery hint
    pub fn with_recovery_hint(mut self, hint: String) -> Self {
        self.recovery_hint = Some(hint);
        self
    }

    /// Get the suggested recovery strategy
    pub fn recovery_strategy(&self) -> RecoveryStrategy {
        match &self.error {
            ParseError::Html(HtmlError::SizeExceeded { .. }) => RecoveryStrategy::Abort,
            ParseError::Css(CssError::RuleLimitExceeded { .. }) => RecoveryStrategy::Abort,
            ParseError::Html(HtmlError::InvalidAttribute { .. }) => RecoveryStrategy::UseDefaults,
            ParseError::Css(CssError::UnsupportedProperty { .. }) => RecoveryStrategy::Skip,
            ParseError::Css(CssError::InvalidValue { .. }) => RecoveryStrategy::UseDefaults,
            ParseError::Selector(SelectorError::UnsupportedSelector { .. }) => RecoveryStrategy::Skip,
            _ => RecoveryStrategy::AutoFix,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_html_error_display() {
        let error = HtmlError::InvalidStructure {
            line: Some(10),
            column: Some(5),
            message: "Unclosed tag".to_string(),
        };
        assert!(error.to_string().contains("10:5"));
        assert!(error.to_string().contains("Unclosed tag"));
    }

    #[test]
    fn test_css_error_display() {
        let error = CssError::InvalidValue {
            property: "color".to_string(),
            value: "invalid".to_string(),
            expected: "color value".to_string(),
        };
        assert!(error.to_string().contains("color"));
        assert!(error.to_string().contains("invalid"));
    }

    #[test]
    fn test_error_conversion() {
        let parse_error = ParseError::Html(HtmlError::SizeExceeded {
            actual: 1000,
            limit: 500,
        });
        let webpdf_error: WebPdfError = parse_error.into();
        
        match webpdf_error {
            WebPdfError::HtmlParseError { message, line: _, column: _ } => {
                assert!(message.contains("1000"));
                assert!(message.contains("500"));
            }
            _ => panic!("Expected HtmlParseError"),
        }
    }

    #[test]
    fn test_recovery_strategy() {
        let context = ParseContext::new("test.html".to_string());
        let error_with_context = ParseErrorWithContext::new(
            ParseError::Html(HtmlError::SizeExceeded { actual: 1000, limit: 500 }),
            context,
        );
        
        assert_eq!(error_with_context.recovery_strategy(), RecoveryStrategy::Abort);
    }
}