//! # WebPDF Configuration Framework
//!
//! Hierarchical configuration system with builder patterns, validation, and defaults.
//! Provides comprehensive configuration options for all WebPDF modules.

use crate::utils::error::{WebPdfError, WebPdfResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Main configuration for the WebPDF library
/// 
/// This is the root configuration that contains all module-specific configurations
/// and provides a unified interface for configuring the entire WebPDF engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Parser module configuration
    pub parser: ParserConfig,
    /// Style computation configuration
    pub style: StyleConfig,
    /// Layout engine configuration
    pub layout: LayoutConfig,
    /// Rendering configuration
    pub render: RenderConfig,
    /// Text engine configuration
    pub text: TextConfig,
    /// Debug and development configuration
    pub debug: DebugConfig,
}

/// Configuration for HTML/CSS parsing operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParserConfig {
    /// Enable strict HTML parsing (reject malformed HTML)
    pub strict_html: bool,
    /// Allow loading of external resources (images, fonts, etc.)
    pub allow_external_resources: bool,
    /// Maximum document size in bytes to parse
    pub max_document_size: usize,
    /// Enable automatic encoding detection
    pub encoding_detection: bool,
    /// Maximum number of CSS rules to process
    pub max_css_rules: usize,
    /// Timeout for external resource loading in milliseconds
    pub resource_timeout_ms: u64,
}

/// Configuration for CSS style computation and cascading
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleConfig {
    /// Enable CSS Grid layout support
    pub enable_css_grid: bool,
    /// Enable CSS Flexbox layout support
    pub enable_flexbox: bool,
    /// Enable CSS animations and transitions
    pub enable_animations: bool,
    /// Maximum CSS specificity value to prevent overflow
    pub max_specificity: u32,
    /// Enable cascade computation optimizations
    pub cascade_optimization: bool,
    /// Enable style inheritance caching
    pub inheritance_caching: bool,
    /// Maximum computed style cache size
    pub max_cache_size: usize,
    /// Default viewport width for style computation
    pub viewport_width: Option<f32>,
    /// Default viewport height for style computation
    pub viewport_height: Option<f32>,
}

/// Configuration for layout computation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutConfig {
    /// Default viewport width for layout calculations
    pub viewport_width: f32,
    /// Default viewport height for layout calculations
    pub viewport_height: f32,
    /// Enable subpixel layout precision
    pub enable_subpixel_layout: bool,
    /// Text measurement cache size
    pub text_measurement_cache_size: usize,
    /// Enable layout computation caching
    pub layout_cache_enabled: bool,
    /// Maximum layout tree depth to prevent infinite recursion
    pub max_layout_depth: usize,
    /// Enable parallel layout computation
    pub parallel_layout: bool,
}

/// Configuration for PDF rendering
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderConfig {
    /// Rendering resolution in DPI
    pub dpi: f32,
    /// PDF compression level (0-9, where 9 is maximum compression)
    pub compression_level: u8,
    /// Embed fonts in the PDF document
    pub embed_fonts: bool,
    /// Optimize PDF for print output
    pub optimize_for_print: bool,
    /// Enable multi-threaded rendering
    pub multi_threading: bool,
    /// Image quality for embedded images (0-100)
    pub image_quality: u8,
    /// Maximum image resolution to embed
    pub max_image_resolution: (u32, u32),
    /// Enable PDF/A compliance
    pub pdf_a_compliance: bool,
}

/// Configuration for text rendering and typography
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextConfig {
    /// Default font family for text
    pub default_font_family: String,
    /// Default font size in points
    pub default_font_size: f32,
    /// Enable font fallback chain
    pub font_fallback_enabled: bool,
    /// Enable advanced text shaping (ligatures, kerning)
    pub text_shaping_enabled: bool,
    /// Enable ligatures in text rendering
    pub ligatures_enabled: bool,
    /// Custom font directories to search
    pub custom_font_dirs: Vec<String>,
    /// Font loading timeout in milliseconds
    pub font_loading_timeout_ms: u64,
    /// Maximum font file size to load in bytes
    pub max_font_file_size: usize,
}

/// Configuration for debugging and development features
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugConfig {
    /// Enable debug output and logging
    pub enable_debug: bool,
    /// Show layout boxes in debug output
    pub show_layout_boxes: bool,
    /// Show computed styles in debug output
    pub show_computed_styles: bool,
    /// Enable performance metrics collection
    pub performance_metrics: bool,
    /// Enable memory usage tracking
    pub memory_tracking: bool,
    /// Enable DOM tree visualization
    pub show_dom_tree: bool,
    /// Enable style cascade visualization
    pub show_style_cascade: bool,
    /// Output file path for debug information
    pub debug_output_path: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            parser: ParserConfig::default(),
            style: StyleConfig::default(),
            layout: LayoutConfig::default(),
            render: RenderConfig::default(),
            text: TextConfig::default(),
            debug: DebugConfig::default(),
        }
    }
}

impl Default for ParserConfig {
    fn default() -> Self {
        Self {
            strict_html: false,
            allow_external_resources: true,
            max_document_size: 50 * 1024 * 1024, // 50MB
            encoding_detection: true,
            max_css_rules: 10000,
            resource_timeout_ms: 30000, // 30 seconds
        }
    }
}

impl Default for StyleConfig {
    fn default() -> Self {
        Self {
            enable_css_grid: true,
            enable_flexbox: true,
            enable_animations: false, // Disabled for PDF output
            max_specificity: 1000000,
            cascade_optimization: true,
            inheritance_caching: true,
            max_cache_size: 1000,
            viewport_width: None,
            viewport_height: None,
        }
    }
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            viewport_width: 800.0,
            viewport_height: 600.0,
            enable_subpixel_layout: true,
            text_measurement_cache_size: 1000,
            layout_cache_enabled: true,
            max_layout_depth: 100,
            parallel_layout: true,
        }
    }
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            dpi: 96.0,
            compression_level: 6,
            embed_fonts: true,
            optimize_for_print: false,
            multi_threading: true,
            image_quality: 85,
            max_image_resolution: (4096, 4096),
            pdf_a_compliance: false,
        }
    }
}

impl Default for TextConfig {
    fn default() -> Self {
        Self {
            default_font_family: "serif".to_string(),
            default_font_size: 12.0,
            font_fallback_enabled: true,
            text_shaping_enabled: true,
            ligatures_enabled: true,
            custom_font_dirs: vec![],
            font_loading_timeout_ms: 5000, // 5 seconds
            max_font_file_size: 10 * 1024 * 1024, // 10MB
        }
    }
}

impl Default for DebugConfig {
    fn default() -> Self {
        Self {
            enable_debug: false,
            show_layout_boxes: false,
            show_computed_styles: false,
            performance_metrics: false,
            memory_tracking: false,
            show_dom_tree: false,
            show_style_cascade: false,
            debug_output_path: None,
        }
    }
}

impl Config {
    /// Create a new configuration with default values
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a configuration builder for fluent API
    pub fn builder() -> ConfigBuilder {
        ConfigBuilder::new()
    }

    /// Validate the entire configuration
    pub fn validate(&self) -> WebPdfResult<()> {
        self.parser.validate()?;
        self.style.validate()?;
        self.layout.validate()?;
        self.render.validate()?;
        self.text.validate()?;
        self.debug.validate()?;
        Ok(())
    }

    /// Load configuration from a JSON file
    pub fn from_file<P: AsRef<std::path::Path>>(path: P) -> WebPdfResult<Self> {
        let content = std::fs::read_to_string(&path).map_err(|e| {
            WebPdfError::ConfigLoadError {
                message: format!("Failed to read config file '{}': {}", 
                    path.as_ref().display(), e),
            }
        })?;

        let config: Config = serde_json::from_str(&content).map_err(|e| {
            WebPdfError::ConfigLoadError {
                message: format!("Failed to parse config file '{}': {}", 
                    path.as_ref().display(), e),
            }
        })?;

        config.validate()?;
        Ok(config)
    }

    /// Save configuration to a JSON file
    pub fn to_file<P: AsRef<std::path::Path>>(&self, path: P) -> WebPdfResult<()> {
        self.validate()?;

        let content = serde_json::to_string_pretty(self).map_err(|e| {
            WebPdfError::ConfigError {
                field: "serialization".to_string(),
                message: format!("Failed to serialize config: {}", e),
            }
        })?;

        std::fs::write(&path, content).map_err(|e| {
            WebPdfError::ConfigError {
                field: "file_write".to_string(),
                message: format!("Failed to write config to '{}': {}", 
                    path.as_ref().display(), e),
            }
        })?;

        Ok(())
    }

    /// Merge another configuration into this one
    pub fn merge(&mut self, other: &Config) {
        // Note: This is a simplified merge. In production, you might want more sophisticated merging logic
        self.parser = other.parser.clone();
        self.style = other.style.clone();
        self.layout = other.layout.clone();
        self.render = other.render.clone();
        self.text = other.text.clone();
        self.debug = other.debug.clone();
    }
}

impl ParserConfig {
    /// Validate parser configuration
    pub fn validate(&self) -> WebPdfResult<()> {
        if self.max_document_size == 0 {
            return Err(WebPdfError::ConfigError {
                field: "parser.max_document_size".to_string(),
                message: "must be greater than zero".to_string(),
            });
        }

        if self.max_css_rules == 0 {
            return Err(WebPdfError::ConfigError {
                field: "parser.max_css_rules".to_string(),
                message: "must be greater than zero".to_string(),
            });
        }

        if self.resource_timeout_ms == 0 {
            return Err(WebPdfError::ConfigError {
                field: "parser.resource_timeout_ms".to_string(),
                message: "must be greater than zero".to_string(),
            });
        }

        Ok(())
    }
}

impl StyleConfig {
    /// Validate style configuration
    pub fn validate(&self) -> WebPdfResult<()> {
        if self.max_specificity == 0 {
            return Err(WebPdfError::ConfigError {
                field: "style.max_specificity".to_string(),
                message: "must be greater than zero".to_string(),
            });
        }

        if self.max_cache_size == 0 {
            return Err(WebPdfError::ConfigError {
                field: "style.max_cache_size".to_string(),
                message: "must be greater than zero".to_string(),
            });
        }

        Ok(())
    }
}

impl LayoutConfig {
    /// Validate layout configuration
    pub fn validate(&self) -> WebPdfResult<()> {
        if self.viewport_width <= 0.0 {
            return Err(WebPdfError::ConfigError {
                field: "layout.viewport_width".to_string(),
                message: "must be greater than zero".to_string(),
            });
        }

        if self.viewport_height <= 0.0 {
            return Err(WebPdfError::ConfigError {
                field: "layout.viewport_height".to_string(),
                message: "must be greater than zero".to_string(),
            });
        }

        if self.max_layout_depth == 0 {
            return Err(WebPdfError::ConfigError {
                field: "layout.max_layout_depth".to_string(),
                message: "must be greater than zero".to_string(),
            });
        }

        Ok(())
    }
}

impl RenderConfig {
    /// Validate render configuration
    pub fn validate(&self) -> WebPdfResult<()> {
        if self.dpi <= 0.0 {
            return Err(WebPdfError::ConfigError {
                field: "render.dpi".to_string(),
                message: "must be greater than zero".to_string(),
            });
        }

        if self.compression_level > 9 {
            return Err(WebPdfError::ConfigError {
                field: "render.compression_level".to_string(),
                message: "must be between 0 and 9".to_string(),
            });
        }

        if self.image_quality > 100 {
            return Err(WebPdfError::ConfigError {
                field: "render.image_quality".to_string(),
                message: "must be between 0 and 100".to_string(),
            });
        }

        if self.max_image_resolution.0 == 0 || self.max_image_resolution.1 == 0 {
            return Err(WebPdfError::ConfigError {
                field: "render.max_image_resolution".to_string(),
                message: "width and height must be greater than zero".to_string(),
            });
        }

        Ok(())
    }
}

impl TextConfig {
    /// Validate text configuration
    pub fn validate(&self) -> WebPdfResult<()> {
        if self.default_font_size <= 0.0 {
            return Err(WebPdfError::ConfigError {
                field: "text.default_font_size".to_string(),
                message: "must be greater than zero".to_string(),
            });
        }

        if self.default_font_family.is_empty() {
            return Err(WebPdfError::ConfigError {
                field: "text.default_font_family".to_string(),
                message: "cannot be empty".to_string(),
            });
        }

        if self.font_loading_timeout_ms == 0 {
            return Err(WebPdfError::ConfigError {
                field: "text.font_loading_timeout_ms".to_string(),
                message: "must be greater than zero".to_string(),
            });
        }

        if self.max_font_file_size == 0 {
            return Err(WebPdfError::ConfigError {
                field: "text.max_font_file_size".to_string(),
                message: "must be greater than zero".to_string(),
            });
        }

        Ok(())
    }
}

impl DebugConfig {
    /// Validate debug configuration
    pub fn validate(&self) -> WebPdfResult<()> {
        // Debug configuration is generally permissive, but we can validate paths
        if let Some(ref path) = self.debug_output_path {
            if path.is_empty() {
                return Err(WebPdfError::ConfigError {
                    field: "debug.debug_output_path".to_string(),
                    message: "cannot be empty if specified".to_string(),
                });
            }
        }
        Ok(())
    }
}

/// Builder for creating configurations with a fluent API
pub struct ConfigBuilder {
    config: Config,
}

impl ConfigBuilder {
    /// Create a new configuration builder
    pub fn new() -> Self {
        Self {
            config: Config::default(),
        }
    }

    /// Configure parser settings
    pub fn parser(mut self, parser: ParserConfig) -> Self {
        self.config.parser = parser;
        self
    }

    /// Configure style settings
    pub fn style(mut self, style: StyleConfig) -> Self {
        self.config.style = style;
        self
    }

    /// Configure layout settings
    pub fn layout(mut self, layout: LayoutConfig) -> Self {
        self.config.layout = layout;
        self
    }

    /// Configure rendering settings
    pub fn render(mut self, render: RenderConfig) -> Self {
        self.config.render = render;
        self
    }

    /// Configure text settings
    pub fn text(mut self, text: TextConfig) -> Self {
        self.config.text = text;
        self
    }

    /// Configure debug settings
    pub fn debug(mut self, debug: DebugConfig) -> Self {
        self.config.debug = debug;
        self
    }

    /// Set viewport dimensions
    pub fn viewport(mut self, width: f32, height: f32) -> Self {
        self.config.layout.viewport_width = width;
        self.config.layout.viewport_height = height;
        self
    }

    /// Set DPI for rendering
    pub fn dpi(mut self, dpi: f32) -> Self {
        self.config.render.dpi = dpi;
        self
    }

    /// Enable or disable debug mode
    pub fn debug_mode(mut self, enabled: bool) -> Self {
        self.config.debug.enable_debug = enabled;
        self
    }

    /// Set default font family
    pub fn default_font(mut self, family: impl Into<String>) -> Self {
        self.config.text.default_font_family = family.into();
        self
    }

    /// Set default font size
    pub fn font_size(mut self, size: f32) -> Self {
        self.config.text.default_font_size = size;
        self
    }

    /// Build and validate the configuration
    pub fn build(self) -> WebPdfResult<Config> {
        self.config.validate()?;
        Ok(self.config)
    }

    /// Build without validation (for testing)
    pub fn build_unchecked(self) -> Config {
        self.config
    }
}

impl Default for ConfigBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_builder() {
        let config = Config::builder()
            .viewport(1024.0, 768.0)
            .dpi(150.0)
            .default_font("Arial")
            .font_size(14.0)
            .debug_mode(true)
            .build()
            .unwrap();

        assert_eq!(config.layout.viewport_width, 1024.0);
        assert_eq!(config.layout.viewport_height, 768.0);
        assert_eq!(config.render.dpi, 150.0);
        assert_eq!(config.text.default_font_family, "Arial");
        assert_eq!(config.text.default_font_size, 14.0);
        assert!(config.debug.enable_debug);
    }

    #[test]
    fn test_config_validation() {
        let mut config = Config::default();
        
        // Test invalid viewport width
        config.layout.viewport_width = -1.0;
        assert!(config.validate().is_err());
        
        // Reset and test invalid DPI
        config.layout.viewport_width = 800.0;
        config.render.dpi = 0.0;
        assert!(config.validate().is_err());
        
        // Reset and test invalid font size
        config.render.dpi = 96.0;
        config.text.default_font_size = -1.0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_config_serialization() {
        let config = Config::default();
        let json = serde_json::to_string(&config).unwrap();
        let deserialized: Config = serde_json::from_str(&json).unwrap();
        
        assert!(deserialized.validate().is_ok());
    }

    #[test]
    fn test_individual_config_validation() {
        let mut parser_config = ParserConfig::default();
        parser_config.max_document_size = 0;
        assert!(parser_config.validate().is_err());

        let mut style_config = StyleConfig::default();
        style_config.max_specificity = 0;
        assert!(style_config.validate().is_err());

        let mut text_config = TextConfig::default();
        text_config.default_font_family = "".to_string();
        assert!(text_config.validate().is_err());
    }
}