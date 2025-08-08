//! Font management system using Parley and Krilla
//!
//! This module provides font loading, caching, and management functionality
//! using Parley's FontContext for font database operations and Krilla's Font
//! for PDF rendering integration.

use crate::style::computed::{ComputedStyle, PropertyValue};
use crate::utils::error::WebPdfError;
use krilla::text::Font as KrillaFont;
use parley::style::{FontFamily, GenericFamily};
use parley::{FontContext, FontStack, FontWeight};
use parley::fontique::{Collection, CollectionOptions, Blob};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::borrow::Cow;

/// Text brush for rendering styled text with Parley
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextBrush {
    /// RGBA color values for text rendering
    pub color: [u8; 4],
}

impl Default for TextBrush {
    fn default() -> Self {
        Self {
            color: [0, 0, 0, 255], // Black
        }
    }
}

/// Font descriptor for font matching and caching
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct FontDescriptor {
    pub family: String,
    pub weight: u16,
    pub style: FontStyle,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum FontStyle {
    Normal,
    Italic,
    Oblique,
}

impl Default for FontDescriptor {
    fn default() -> Self {
        Self {
            family: "system-ui".to_string(),
            weight: 400,
            style: FontStyle::Normal,
        }
    }
}

/// Font manager that coordinates Parley and Krilla font operations
pub struct FontManager {
    /// Parley font context for font database operations
    font_context: FontContext,
    /// Cache mapping font IDs to Krilla fonts for PDF rendering
    krilla_font_cache: HashMap<u64, Arc<KrillaFont>>,
    /// Cache mapping font descriptors to font families (simplified)
    font_family_cache: HashMap<FontDescriptor, String>,
}

impl FontManager {
    /// Create a new font manager instance
    pub fn new() -> Self {
        let font_context = Self::create_font_context();
        
        Self {
            font_context,
            krilla_font_cache: HashMap::new(),
            font_family_cache: HashMap::new(),
        }
    }
    
    /// Create a FontContext with proper font loading
    fn create_font_context() -> FontContext {
        let mut collection = Collection::new(CollectionOptions {
            shared: false,
            system_fonts: true, // Enable system fonts
        });
        
        // Load custom fonts from assets/fonts directory
        if let Err(e) = Self::load_fonts(&mut collection) {
            eprintln!("Warning: Failed to load custom fonts: {}", e);
        }
        
        FontContext {
            collection,
            source_cache: Default::default(),
        }
    }
    
    /// Load fonts from assets/fonts directory
    fn load_fonts(collection: &mut Collection) -> std::io::Result<()> {
        let font_dir = std::path::Path::new("assets/fonts");
        if !font_dir.exists() {
            eprintln!("Warning: assets/fonts directory not found");
            return Ok(()); // Don't error, just continue with system fonts
        }
        
        // Load specific font files we know exist
        let font_files = [
            "NotoSans-Regular.ttf",
            "NotoSansArabic-Regular.ttf",
            "NotoSansCJKsc-Regular.otf",
        ];
        
        for font_file in &font_files {
            let font_path = font_dir.join(font_file);
            if let Ok(font_data) = std::fs::read(&font_path) {
                collection.register_fonts(Blob::new(Arc::new(font_data)), None);
                println!("Loaded font: {}", font_file);
            } else {
                eprintln!("Failed to read font file: {}", font_path.display());
            }
        }
        
        Ok(())
    }
    /// Create a proper FontStack for the given font family
    pub fn create_font_stack<'a>(&self, family_name: &'a str) -> FontStack<'a> {
        match family_name {
            "system-ui" | "ui-sans-serif" => {
                static SYSTEM_UI_FAMILIES: &[FontFamily] = &[
                    FontFamily::Named(Cow::Borrowed("Noto Sans")),
                    FontFamily::Generic(GenericFamily::SystemUi),
                    FontFamily::Generic(GenericFamily::SansSerif),
                ];
                FontStack::List(Cow::Borrowed(SYSTEM_UI_FAMILIES))
            },
            "sans-serif" => {
                static SANS_SERIF_FAMILIES: &[FontFamily] = &[
                    FontFamily::Named(Cow::Borrowed("Noto Sans")),
                    FontFamily::Generic(GenericFamily::SansSerif),
                ];
                FontStack::List(Cow::Borrowed(SANS_SERIF_FAMILIES))
            },
            "serif" => {
                static SERIF_FAMILIES: &[FontFamily] = &[
                    FontFamily::Generic(GenericFamily::Serif),
                ];
                FontStack::List(Cow::Borrowed(SERIF_FAMILIES))
            },
            "monospace" => {
                static MONOSPACE_FAMILIES: &[FontFamily] = &[
                    FontFamily::Generic(GenericFamily::Monospace),
                ];
                FontStack::List(Cow::Borrowed(MONOSPACE_FAMILIES))
            },
            name => {
                let families = vec![
                    FontFamily::Named(Cow::Borrowed(name)),
                    FontFamily::Named(Cow::Borrowed("Noto Sans")), // Fallback
                    FontFamily::Generic(GenericFamily::SansSerif), // Final fallback
                ];
                FontStack::List(Cow::Owned(families))
            },
        }
    }

    /// Get font family name for the given descriptor
    pub fn get_font_family(&mut self, descriptor: &FontDescriptor) -> String {
        if let Some(cached_family) = self.font_family_cache.get(descriptor) {
            return cached_family.clone();
        }

        // Map font family to system fonts
        let font_family = match descriptor.family.as_str() {
            "serif" | "times" | "times new roman" => "Times New Roman".to_string(),
            "sans-serif" | "arial" | "helvetica" => "Arial".to_string(),
            "monospace" | "courier" | "courier new" => "Courier New".to_string(),
            "system-ui" | "-apple-system" | "blinkmacsystemfont" => "system-ui".to_string(),
            _ => descriptor.family.clone(),
        };

        // Cache the font family
        self.font_family_cache
            .insert(descriptor.clone(), font_family.clone());
        font_family
    }

    /// Get or create a Krilla font for PDF rendering
    pub fn get_krilla_font(
        &mut self,
        font_data: Arc<[u8]>,
        font_index: u32,
        font_id: u64,
    ) -> Result<Arc<KrillaFont>, WebPdfError> {
        if let Some(cached_font) = self.krilla_font_cache.get(&font_id) {
            return Ok(cached_font.clone());
        }

        // Create new Krilla font - convert Arc<[u8]> to Arc<Vec<u8>>
        let font_vec = Arc::new(font_data.to_vec());
        let krilla_font =
            KrillaFont::new(font_vec.into(), font_index).ok_or_else(|| WebPdfError::FontError {
                message: "Failed to create Krilla font".to_string(),
            })?;

        let arc_font = Arc::new(krilla_font);
        self.krilla_font_cache.insert(font_id, arc_font.clone());
        Ok(arc_font)
    }

    /// Get mutable reference to Parley FontContext
    pub fn font_context_mut(&mut self) -> &mut FontContext {
        &mut self.font_context
    }

    /// Get reference to Parley FontContext
    pub fn font_context(&self) -> &FontContext {
        &self.font_context
    }

    /// Parse CSS font-family string into a clean family name
    pub fn parse_font_family(font_family_str: &str) -> String {
        let cleaned = font_family_str.trim().replace("\"", "").replace("'", "");

        // Take the first font family from comma-separated list
        if let Some(first_font) = cleaned.split(',').next() {
            let font = first_font.trim();

            // Map common CSS font families to system fonts
            match font.to_lowercase().as_str() {
                "serif" | "times" | "times new roman" => "Times New Roman".to_string(),
                "sans-serif" | "arial" | "helvetica" => "Arial".to_string(),
                "monospace" | "courier" | "courier new" => "Courier New".to_string(),
                "system-ui" | "-apple-system" | "blinkmacsystemfont" => "system-ui".to_string(),
                _ => font.to_string(),
            }
        } else {
            "system-ui".to_string()
        }
    }

    /// Parse CSS font-weight string into numeric weight
    pub fn parse_font_weight(font_weight_str: &str) -> u16 {
        match font_weight_str.trim().to_lowercase().as_str() {
            "normal" => 400,
            "bold" => 700,
            "bolder" => 900,
            "lighter" => 300,
            "100" => 100,
            "200" => 200,
            "300" => 300,
            "400" => 400,
            "500" => 500,
            "600" => 600,
            "700" => 700,
            "800" => 800,
            "900" => 900,
            _ => {
                // Try to parse as number
                font_weight_str.parse::<u16>().unwrap_or(400)
            }
        }
    }

    /// Parse CSS font-style string into FontStyle enum
    pub fn parse_font_style(font_style_str: &str) -> FontStyle {
        match font_style_str.trim().to_lowercase().as_str() {
            "italic" => FontStyle::Italic,
            "oblique" => FontStyle::Oblique,
            _ => FontStyle::Normal,
        }
    }

    /// Create a FontDescriptor from CSS properties
    pub fn create_font_descriptor(
        family: Option<&str>,
        weight: Option<&str>,
        style: Option<&str>,
    ) -> FontDescriptor {
        FontDescriptor {
            family: family
                .map(Self::parse_font_family)
                .unwrap_or_else(|| "system-ui".to_string()),
            weight: weight.map(Self::parse_font_weight).unwrap_or(400),
            style: style
                .map(Self::parse_font_style)
                .unwrap_or(FontStyle::Normal),
        }
    }

    /// Create a FontDescriptor from computed styles
    pub fn create_font_descriptor_from_computed_style(
        computed_style: &ComputedStyle,
    ) -> FontDescriptor {
        let family = computed_style
            .properties
            .get("font-family")
            .and_then(|v| match v {
                PropertyValue::String(s) => Some(s.as_str()),
                _ => None,
            });
        let weight = computed_style
            .properties
            .get("font-weight")
            .and_then(|v| match v {
                PropertyValue::String(s) => Some(s.as_str()),
                _ => None,
            });
        let style = computed_style
            .properties
            .get("font-style")
            .and_then(|v| match v {
                PropertyValue::String(s) => Some(s.as_str()),
                _ => None,
            });

        Self::create_font_descriptor(family, weight, style)
    }

    /// Extract font size from computed styles with fallback
    pub fn get_font_size_from_computed_style(computed_style: &ComputedStyle) -> f32 {
        if let Some(PropertyValue::String(font_size_str)) =
            computed_style.properties.get("font-size")
        {
            Self::parse_font_size(font_size_str).unwrap_or(16.0)
        } else {
            16.0
        }
    }

    /// Extract text color from computed styles with fallback
    pub fn get_text_color_from_computed_style(computed_style: &ComputedStyle) -> [u8; 4] {
        if let Some(PropertyValue::String(color_str)) = computed_style.properties.get("color") {
            parse_css_color(color_str).unwrap_or([0, 0, 0, 255])
        } else {
            [0, 0, 0, 255]
        }
    }

    /// Parse CSS font size string to pixels
    pub fn parse_font_size(font_size_str: &str) -> Option<f32> {
        let trimmed = font_size_str.trim().to_lowercase();

        if let Some(px_pos) = trimmed.find("px") {
            trimmed[..px_pos].parse::<f32>().ok()
        } else if let Some(pt_pos) = trimmed.find("pt") {
            // Convert points to pixels (1pt = 1.33px approximately)
            trimmed[..pt_pos].parse::<f32>().ok().map(|pt| pt * 1.33)
        } else if let Some(em_pos) = trimmed.find("em") {
            // Convert em to pixels (assuming 1em = 16px base)
            trimmed[..em_pos].parse::<f32>().ok().map(|em| em * 16.0)
        } else if let Some(rem_pos) = trimmed.find("rem") {
            // Convert rem to pixels (assuming 1rem = 16px base)
            trimmed[..rem_pos].parse::<f32>().ok().map(|rem| rem * 16.0)
        } else if let Some(percent_pos) = trimmed.find("%") {
            // Convert percentage Implement proper font loading systemto pixels (assuming 100% = 16px base)
            trimmed[..percent_pos]
                .parse::<f32>()
                .ok()
                .map(|percent| (percent / 100.0) * 16.0)
        } else {
            // Try to parse as plain number (assume pixels)
            trimmed.parse::<f32>().ok()
        }
    }

    /// Check if element should be bold based on computed styles and element context
    pub fn is_bold_from_computed_style(
        computed_style: &ComputedStyle,
        element_name: Option<&str>,
    ) -> bool {
        // Check CSS font-weight property
        if let Some(PropertyValue::String(weight_str)) =
            computed_style.properties.get("font-weight")
        {
            let weight = Self::parse_font_weight(weight_str);
            if weight >= 600 {
                return true;
            }
        }

        // Check semantic HTML elements
        if let Some(tag) = element_name {
            matches!(
                tag,
                "strong" | "b" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
            )
        } else {
            false
        }
    }

    /// Check if element should be italic based on computed styles and element context
    pub fn is_italic_from_computed_style(
        computed_style: &ComputedStyle,
        element_name: Option<&str>,
    ) -> bool {
        // Check CSS font-style property
        if let Some(PropertyValue::String(style_str)) = computed_style.properties.get("font-style")
        {
            let style = Self::parse_font_style(style_str);
            if matches!(style, FontStyle::Italic | FontStyle::Oblique) {
                return true;
            }
        }

        // Check semantic HTML elements
        if let Some(tag) = element_name {
            matches!(tag, "em" | "i" | "cite" | "var")
        } else {
            false
        }
    }

    /// Convert font weight to Parley FontWeight
    pub fn to_parley_font_weight(weight: u16) -> FontWeight {
        FontWeight::new(weight as f32)
    }

    /// Clear font caches (useful for memory management)
    pub fn clear_caches(&mut self) {
        self.krilla_font_cache.clear();
        self.font_family_cache.clear();
    }

    /// Get cache statistics for monitoring
    pub fn cache_stats(&self) -> FontCacheStats {
        FontCacheStats {
            krilla_fonts_cached: self.krilla_font_cache.len(),
            font_families_cached: self.font_family_cache.len(),
        }
    }
}

impl Default for FontManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Statistics about font cache usage
#[derive(Debug, Clone)]
pub struct FontCacheStats {
    pub krilla_fonts_cached: usize,
    pub font_families_cached: usize,
}

/// Global font manager instance
static FONT_MANAGER: OnceLock<Mutex<FontManager>> = OnceLock::new();

/// Get or create the global font manager
pub fn get_font_manager() -> &'static Mutex<FontManager> {
    FONT_MANAGER.get_or_init(|| Mutex::new(FontManager::new()))
}

/// Create a TextBrush from color components
pub fn create_text_brush(color: [u8; 4]) -> TextBrush {
    TextBrush { color }
}

/// Create a TextBrush from CSS color string
pub fn create_text_brush_from_css(color_str: &str) -> TextBrush {
    let color = parse_css_color(color_str).unwrap_or([0, 0, 0, 255]);
    TextBrush { color }
}

/// Parse CSS color string to RGBA array
fn parse_css_color(color_str: &str) -> Option<[u8; 4]> {
    match color_str.trim().to_lowercase().as_str() {
        "red" => Some([255, 0, 0, 255]),
        "green" => Some([0, 128, 0, 255]),
        "blue" => Some([0, 0, 255, 255]),
        "black" => Some([0, 0, 0, 255]),
        "white" => Some([255, 255, 255, 255]),
        "yellow" => Some([255, 255, 0, 255]),
        "cyan" => Some([0, 255, 255, 255]),
        "magenta" => Some([255, 0, 255, 255]),
        "gray" | "grey" => Some([128, 128, 128, 255]),
        _ => {
            // Try to parse hex colors like #RRGGBB or #RGB
            if color_str.starts_with('#') {
                if color_str.len() == 7 {
                    // #RRGGBB format
                    let r = u8::from_str_radix(&color_str[1..3], 16).ok()?;
                    let g = u8::from_str_radix(&color_str[3..5], 16).ok()?;
                    let b = u8::from_str_radix(&color_str[5..7], 16).ok()?;
                    Some([r, g, b, 255])
                } else if color_str.len() == 4 {
                    // #RGB format - expand to #RRGGBB
                    let r = u8::from_str_radix(&color_str[1..2], 16).ok()? * 17;
                    let g = u8::from_str_radix(&color_str[2..3], 16).ok()? * 17;
                    let b = u8::from_str_radix(&color_str[3..4], 16).ok()? * 17;
                    Some([r, g, b, 255])
                } else {
                    None
                }
            } else {
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_font_family() {
        assert_eq!(FontManager::parse_font_family("Arial"), "Arial");
        assert_eq!(
            FontManager::parse_font_family("'Times New Roman'"),
            "Times New Roman"
        );
        assert_eq!(FontManager::parse_font_family("serif"), "Times New Roman");
        assert_eq!(FontManager::parse_font_family("sans-serif"), "Arial");
        assert_eq!(FontManager::parse_font_family("monospace"), "Courier New");
    }

    #[test]
    fn test_parse_font_weight() {
        assert_eq!(FontManager::parse_font_weight("normal"), 400);
        assert_eq!(FontManager::parse_font_weight("bold"), 700);
        assert_eq!(FontManager::parse_font_weight("600"), 600);
        assert_eq!(FontManager::parse_font_weight("invalid"), 400);
    }

    #[test]
    fn test_parse_css_color() {
        assert_eq!(parse_css_color("red"), Some([255, 0, 0, 255]));
        assert_eq!(parse_css_color("#ff0000"), Some([255, 0, 0, 255]));
        assert_eq!(parse_css_color("#f00"), Some([255, 0, 0, 255]));
        assert_eq!(parse_css_color("invalid"), None);
    }

    #[test]
    fn test_font_descriptor_creation() {
        let desc = FontManager::create_font_descriptor(Some("Arial"), Some("bold"), Some("italic"));
        assert_eq!(desc.family, "Arial");
        assert_eq!(desc.weight, 700);
        assert_eq!(desc.style, FontStyle::Italic);
    }

    #[test]
    fn test_parse_font_size() {
        assert_eq!(FontManager::parse_font_size("16px"), Some(16.0));
        assert_eq!(FontManager::parse_font_size("12pt"), Some(12.0 * 1.33));
        assert_eq!(FontManager::parse_font_size("1.5em"), Some(1.5 * 16.0));
        assert_eq!(FontManager::parse_font_size("120%"), Some(1.2 * 16.0));
        assert_eq!(FontManager::parse_font_size("invalid"), None);
    }

    #[test]
    fn test_text_brush_creation() {
        let brush = create_text_brush([255, 0, 0, 255]);
        assert_eq!(brush.color, [255, 0, 0, 255]);

        let css_brush = create_text_brush_from_css("red");
        assert_eq!(css_brush.color, [255, 0, 0, 255]);
    }
}
