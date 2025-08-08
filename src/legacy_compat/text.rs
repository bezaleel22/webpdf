//! # Legacy Text Module Compatibility
//!
//! This module provides backward compatibility for legacy text and font management APIs
//! while internally mapping to the enhanced font management and text rendering system.
//!
//! ## Migration Guide
//!
//! ### Legacy API → New API
//!
//! ```rust
//! // OLD (deprecated)
//! use webpdf::legacy_compat::text::{FontManager, Typography, TextLayout};
//! let mut font_mgr = FontManager::new()?;
//! font_mgr.load_font("Arial")?;
//! let layout = TextLayout::new("Hello World", &font_mgr)?;
//!
//! // NEW (recommended)
//! use webpdf::render::text::{FontManager, TextRenderer};
//! let mut font_mgr = FontManager::new();
//! let descriptor = font_mgr.create_font_descriptor(Some("Arial"), None, None);
//! ```

use crate::render::text::fonts::{
    FontManager as NewFontManager, FontDescriptor, FontStyle, TextBrush,
    create_text_brush_from_css,
};
use crate::style::computed::ComputedStyle;
use crate::utils::{WebPdfError, WebPdfResult, clamp};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// Legacy font manager for backward compatibility
///
/// **DEPRECATED:** Use [`render::text::fonts::FontManager`] instead.
/// 
/// This provides a compatibility layer for legacy FontManager APIs.
#[deprecated(since = "2.0.0", note = "Use render::text::fonts::FontManager instead")]
pub struct FontManager {
    /// Internal font manager
    inner: NewFontManager,
    /// Cache of loaded fonts
    loaded_fonts: HashMap<String, FontInfo>,
}

impl FontManager {
    /// Create a new legacy font manager
    ///
    /// **DEPRECATED:** Use [`render::text::fonts::FontManager::new()`] instead.
    #[deprecated(since = "2.0.0", note = "Use render::text::fonts::FontManager::new() instead")]
    pub fn new() -> WebPdfResult<Self> {
        Ok(Self {
            inner: NewFontManager::new(),
            loaded_fonts: HashMap::new(),
        })
    }

    /// Load a font by family name
    ///
    /// **DEPRECATED:** Fonts are loaded automatically in the new system.
    #[deprecated(since = "2.0.0", note = "Fonts are loaded automatically in the new system")]
    pub fn load_font(&mut self, family: &str) -> WebPdfResult<FontId> {
        let descriptor = FontDescriptor {
            family: family.to_string(),
            weight: 400,
            style: FontStyle::Normal,
        };

        let font_family = self.inner.get_font_family(&descriptor);
        let font_id = FontId(self.loaded_fonts.len() as u32);

        self.loaded_fonts.insert(family.to_string(), FontInfo {
            id: font_id,
            family: font_family,
            descriptor,
        });

        Ok(font_id)
    }

    /// Get font information by family name
    ///
    /// **DEPRECATED:** Use font descriptors in the new system.
    #[deprecated(since = "2.0.0", note = "Use font descriptors in the new system")]
    pub fn get_font(&self, family: &str) -> Option<&FontInfo> {
        self.loaded_fonts.get(family)
    }

    /// List all loaded fonts
    ///
    /// **DEPRECATED:** Font enumeration is handled automatically in the new system.
    #[deprecated(since = "2.0.0", note = "Font enumeration is handled automatically in the new system")]
    pub fn list_fonts(&self) -> Vec<&FontInfo> {
        self.loaded_fonts.values().collect()
    }

    /// Clear font cache
    ///
    /// **DEPRECATED:** Use [`render::text::fonts::FontManager::clear_caches()`] instead.
    #[deprecated(since = "2.0.0", note = "Use render::text::fonts::FontManager::clear_caches() instead")]
    pub fn clear_cache(&mut self) {
        self.inner.clear_caches();
        self.loaded_fonts.clear();
    }

    /// Create font descriptor from family and style
    ///
    /// **DEPRECATED:** Use [`render::text::fonts::FontManager::create_font_descriptor()`] instead.
    #[deprecated(since = "2.0.0", note = "Use render::text::fonts::FontManager::create_font_descriptor() instead")]
    pub fn create_descriptor(&self, family: &str, weight: u16, style: FontStyle) -> FontDescriptor {
        FontDescriptor {
            family: family.to_string(),
            weight,
            style,
        }
    }
}

/// Legacy typography settings for backward compatibility
///
/// **DEPRECATED:** Use [`DocumentBuilder`] font settings instead.
#[deprecated(since = "2.0.0", note = "Use DocumentBuilder font settings instead")]
#[derive(Debug, Clone)]
pub struct Typography {
    /// Font family
    pub font_family: String,
    /// Font size in points
    pub font_size: f32,
    /// Line height multiplier
    pub line_height: f32,
    /// Letter spacing in points
    pub letter_spacing: f32,
    /// Word spacing multiplier
    pub word_spacing: f32,
    /// Text color
    pub color: TextColor,
    /// Font weight
    pub weight: FontWeight,
    /// Font style
    pub style: FontVariant,
}

impl Typography {
    /// Create new typography settings
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder`] font settings instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder font settings instead")]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set font family
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::font_family()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::font_family() instead")]
    pub fn font_family(mut self, family: &str) -> Self {
        self.font_family = family.to_string();
        self
    }

    /// Set font size
    ///
    /// **DEPRECATED:** Use [`DocumentBuilder::font_size()`] instead.
    #[deprecated(since = "2.0.0", note = "Use DocumentBuilder::font_size() instead")]
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = clamp(size, 6.0, 72.0);
        self
    }

    /// Set line height
    ///
    /// **DEPRECATED:** Configure via CSS in the new system.
    #[deprecated(since = "2.0.0", note = "Configure via CSS in the new system")]
    pub fn line_height(mut self, height: f32) -> Self {
        self.line_height = clamp(height, 0.5, 3.0);
        self
    }

    /// Set text color
    ///
    /// **DEPRECATED:** Configure via CSS in the new system.
    #[deprecated(since = "2.0.0", note = "Configure via CSS in the new system")]
    pub fn color(mut self, color: TextColor) -> Self {
        self.color = color;
        self
    }

    /// Set font weight
    ///
    /// **DEPRECATED:** Configure via CSS in the new system.
    #[deprecated(since = "2.0.0", note = "Configure via CSS in the new system")]
    pub fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = weight;
        self
    }

    /// Convert to CSS string
    ///
    /// **DEPRECATED:** Use CSS directly in the new system.
    #[deprecated(since = "2.0.0", note = "Use CSS directly in the new system")]
    pub fn to_css(&self) -> String {
        format!(
            "font-family: {}; font-size: {}pt; line-height: {}; color: {}; font-weight: {}; font-style: {};",
            self.font_family,
            self.font_size,
            self.line_height,
            self.color.to_css(),
            self.weight.to_css(),
            self.style.to_css()
        )
    }
}

impl Default for Typography {
    fn default() -> Self {
        Self {
            font_family: "system-ui".to_string(),
            font_size: 16.0,
            line_height: 1.4,
            letter_spacing: 0.0,
            word_spacing: 1.0,
            color: TextColor::Black,
            weight: FontWeight::Normal,
            style: FontVariant::Normal,
        }
    }
}

/// Legacy text layout for backward compatibility
///
/// **DEPRECATED:** Text layout is handled automatically in the new system.
#[deprecated(since = "2.0.0", note = "Text layout is handled automatically in the new system")]
#[derive(Debug)]
pub struct TextLayout {
    /// Text content
    pub content: String,
    /// Typography settings
    pub typography: Typography,
    /// Layout bounds
    pub bounds: TextBounds,
    /// Computed metrics
    pub metrics: Option<TextMetrics>,
}

impl TextLayout {
    /// Create new text layout
    ///
    /// **DEPRECATED:** Text layout is handled automatically in the new system.
    #[deprecated(since = "2.0.0", note = "Text layout is handled automatically in the new system")]
    pub fn new(content: &str, font_manager: &FontManager) -> WebPdfResult<Self> {
        Ok(Self {
            content: content.to_string(),
            typography: Typography::default(),
            bounds: TextBounds::default(),
            metrics: None,
        })
    }

    /// Set typography
    ///
    /// **DEPRECATED:** Configure via CSS in the new system.
    #[deprecated(since = "2.0.0", note = "Configure via CSS in the new system")]
    pub fn typography(mut self, typography: Typography) -> Self {
        self.typography = typography;
        self
    }

    /// Set layout bounds
    ///
    /// **DEPRECATED:** Layout bounds are handled automatically in the new system.
    #[deprecated(since = "2.0.0", note = "Layout bounds are handled automatically in the new system")]
    pub fn bounds(mut self, bounds: TextBounds) -> Self {
        self.bounds = bounds;
        self
    }

    /// Calculate text metrics
    ///
    /// **DEPRECATED:** Text metrics are calculated automatically in the new system.
    #[deprecated(since = "2.0.0", note = "Text metrics are calculated automatically in the new system")]
    pub fn calculate_metrics(&mut self) -> WebPdfResult<&TextMetrics> {
        // Simplified metrics calculation for backward compatibility
        let char_count = self.content.chars().count();
        let estimated_width = char_count as f32 * self.typography.font_size * 0.6;
        let line_count = (estimated_width / self.bounds.width).ceil().max(1.0) as usize;
        let height = line_count as f32 * self.typography.font_size * self.typography.line_height;

        self.metrics = Some(TextMetrics {
            width: estimated_width.min(self.bounds.width),
            height,
            line_count,
            char_count,
            baseline: self.typography.font_size * 0.8,
        });

        Ok(self.metrics.as_ref().unwrap())
    }

    /// Get text metrics
    ///
    /// **DEPRECATED:** Text metrics are calculated automatically in the new system.
    #[deprecated(since = "2.0.0", note = "Text metrics are calculated automatically in the new system")]
    pub fn metrics(&self) -> Option<&TextMetrics> {
        self.metrics.as_ref()
    }
}

/// Legacy font information
#[derive(Debug, Clone)]
pub struct FontInfo {
    /// Font ID
    pub id: FontId,
    /// Font family name
    pub family: String,
    /// Font descriptor
    pub descriptor: FontDescriptor,
}

/// Legacy font ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FontId(pub u32);

/// Legacy text color enumeration
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TextColor {
    Black,
    White,
    Red,
    Green,
    Blue,
    Custom(u8, u8, u8, u8),
}

impl TextColor {
    /// Convert to CSS color string
    pub fn to_css(&self) -> String {
        match self {
            TextColor::Black => "black".to_string(),
            TextColor::White => "white".to_string(),
            TextColor::Red => "red".to_string(),
            TextColor::Green => "green".to_string(),
            TextColor::Blue => "blue".to_string(),
            TextColor::Custom(r, g, b, a) => {
                if *a == 255 {
                    format!("rgb({}, {}, {})", r, g, b)
                } else {
                    format!("rgba({}, {}, {}, {})", r, g, b, *a as f32 / 255.0)
                }
            }
        }
    }

    /// Convert to TextBrush for new system
    pub fn to_text_brush(&self) -> TextBrush {
        let color = match self {
            TextColor::Black => [0, 0, 0, 255],
            TextColor::White => [255, 255, 255, 255],
            TextColor::Red => [255, 0, 0, 255],
            TextColor::Green => [0, 128, 0, 255],
            TextColor::Blue => [0, 0, 255, 255],
            TextColor::Custom(r, g, b, a) => [*r, *g, *b, *a],
        };
        TextBrush { color }
    }
}

/// Legacy font weight enumeration
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FontWeight {
    Light,
    Normal,
    Bold,
    ExtraBold,
}

impl FontWeight {
    /// Convert to CSS font-weight
    pub fn to_css(&self) -> &'static str {
        match self {
            FontWeight::Light => "300",
            FontWeight::Normal => "normal",
            FontWeight::Bold => "bold",
            FontWeight::ExtraBold => "800",
        }
    }

    /// Convert to numeric weight
    pub fn to_numeric(&self) -> u16 {
        match self {
            FontWeight::Light => 300,
            FontWeight::Normal => 400,
            FontWeight::Bold => 700,
            FontWeight::ExtraBold => 800,
        }
    }
}

/// Legacy font variant enumeration
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FontVariant {
    Normal,
    Italic,
    Oblique,
}

impl FontVariant {
    /// Convert to CSS font-style
    pub fn to_css(&self) -> &'static str {
        match self {
            FontVariant::Normal => "normal",
            FontVariant::Italic => "italic",
            FontVariant::Oblique => "oblique",
        }
    }

    /// Convert to new FontStyle
    pub fn to_font_style(&self) -> FontStyle {
        match self {
            FontVariant::Normal => FontStyle::Normal,
            FontVariant::Italic => FontStyle::Italic,
            FontVariant::Oblique => FontStyle::Oblique,
        }
    }
}

/// Legacy text bounds
#[derive(Debug, Clone, Copy)]
pub struct TextBounds {
    /// Maximum width
    pub width: f32,
    /// Maximum height (optional)
    pub height: Option<f32>,
}

impl TextBounds {
    /// Create new text bounds
    pub fn new(width: f32) -> Self {
        Self {
            width: clamp(width, 10.0, 10000.0),
            height: None,
        }
    }

    /// Set height constraint
    pub fn with_height(mut self, height: f32) -> Self {
        self.height = Some(clamp(height, 10.0, 10000.0));
        self
    }
}

impl Default for TextBounds {
    fn default() -> Self {
        Self {
            width: 600.0,
            height: None,
        }
    }
}

/// Legacy text metrics
#[derive(Debug, Clone)]
pub struct TextMetrics {
    /// Actual text width
    pub width: f32,
    /// Actual text height
    pub height: f32,
    /// Number of lines
    pub line_count: usize,
    /// Number of characters
    pub char_count: usize,
    /// Baseline position
    pub baseline: f32,
}

/// Legacy text style builder
///
/// **DEPRECATED:** Use CSS styles in the new system.
#[deprecated(since = "2.0.0", note = "Use CSS styles in the new system")]
#[derive(Debug, Clone)]
pub struct TextStyle {
    /// Typography settings
    pub typography: Typography,
}

impl TextStyle {
    /// Create new text style
    ///
    /// **DEPRECATED:** Use CSS styles in the new system.
    #[deprecated(since = "2.0.0", note = "Use CSS styles in the new system")]
    pub fn new() -> Self {
        Self {
            typography: Typography::default(),
        }
    }

    /// Apply typography
    ///
    /// **DEPRECATED:** Use CSS styles in the new system.
    #[deprecated(since = "2.0.0", note = "Use CSS styles in the new system")]
    pub fn typography(mut self, typography: Typography) -> Self {
        self.typography = typography;
        self
    }
}

impl Default for TextStyle {
    fn default() -> Self {
        Self::new()
    }
}

/// Get global legacy font manager instance
///
/// **DEPRECATED:** Use [`render::text::fonts::get_font_manager()`] instead.
#[deprecated(since = "2.0.0", note = "Use render::text::fonts::get_font_manager() instead")]
pub fn get_global_font_manager() -> &'static Mutex<FontManager> {
    static LEGACY_FONT_MANAGER: OnceLock<Mutex<FontManager>> = OnceLock::new();
    LEGACY_FONT_MANAGER.get_or_init(|| {
        Mutex::new(FontManager::new().expect("Failed to create legacy font manager"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(deprecated)]
    fn test_legacy_font_manager() {
        let mut font_mgr = FontManager::new().expect("Failed to create font manager");
        let font_id = font_mgr.load_font("Arial").expect("Failed to load font");
        
        let font_info = font_mgr.get_font("Arial").expect("Font not found");
        assert_eq!(font_info.id, font_id);
        assert_eq!(font_info.family, "Arial");
    }

    #[test]
    #[allow(deprecated)]
    fn test_legacy_typography() {
        let typography = Typography::new()
            .font_family("Arial")
            .font_size(14.0)
            .line_height(1.5)
            .color(TextColor::Blue)
            .weight(FontWeight::Bold);

        assert_eq!(typography.font_family, "Arial");
        assert_eq!(typography.font_size, 14.0);
        assert_eq!(typography.line_height, 1.5);

        let css = typography.to_css();
        assert!(css.contains("Arial"));
        assert!(css.contains("14pt"));
        assert!(css.contains("bold"));
    }

    #[test]
    #[allow(deprecated)]
    fn test_legacy_text_layout() {
        let font_mgr = FontManager::new().expect("Failed to create font manager");
        let mut layout = TextLayout::new("Hello, World!", &font_mgr)
            .expect("Failed to create text layout");

        layout = layout.bounds(TextBounds::new(200.0));
        let metrics = layout.calculate_metrics().expect("Failed to calculate metrics");
        
        assert!(metrics.width > 0.0);
        assert!(metrics.height > 0.0);
        assert!(metrics.char_count > 0);
    }

    #[test]
    #[allow(deprecated)]
    fn test_legacy_text_color() {
        let black = TextColor::Black;
        assert_eq!(black.to_css(), "black");

        let custom = TextColor::Custom(255, 128, 0, 255);
        assert_eq!(custom.to_css(), "rgb(255, 128, 0)");

        let transparent = TextColor::Custom(255, 0, 0, 128);
        assert_eq!(transparent.to_css(), "rgba(255, 0, 0, 0.5019608)");
    }

    #[test]
    #[allow(deprecated)]
    fn test_legacy_font_weight() {
        assert_eq!(FontWeight::Normal.to_css(), "normal");
        assert_eq!(FontWeight::Bold.to_css(), "bold");
        assert_eq!(FontWeight::Normal.to_numeric(), 400);
        assert_eq!(FontWeight::Bold.to_numeric(), 700);
    }

    #[test]
    #[allow(deprecated)]
    fn test_legacy_text_bounds() {
        let bounds = TextBounds::new(300.0).with_height(200.0);
        assert_eq!(bounds.width, 300.0);
        assert_eq!(bounds.height, Some(200.0));
    }
}