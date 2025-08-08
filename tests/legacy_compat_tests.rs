//! # Legacy Compatibility Tests
//!
//! This test suite ensures that all legacy APIs continue to work correctly
//! and provide the same functionality as before while mapping to the new architecture.

use webpdf::legacy_compat::{
    core::{Document, Pipeline, LegacyConfigBuilder, html_to_pdf, html_css_to_pdf},
    embedded::{EmbeddedDocument, EmbeddedDocumentBuilder, ValidationLevel},
    text::{FontManager, Typography, TextLayout, TextColor, FontWeight, FontVariant, TextBounds},
};
use webpdf::{Config, WebPdfResult};

#[test]
#[allow(deprecated)]
fn test_legacy_document_basic_functionality() {
    let mut doc = Document::new().expect("Failed to create document");
    
    // Test basic HTML processing
    let pdf = doc.process_html("<h1>Hello World</h1>").expect("Failed to process HTML");
    assert!(!pdf.is_empty(), "PDF should not be empty");
    
    // Test HTML + CSS processing
    let pdf = doc.process_html_css(
        "<h1>Hello World</h1>",
        "h1 { color: blue; font-size: 24px; }"
    ).expect("Failed to process HTML with CSS");
    assert!(!pdf.is_empty(), "PDF with CSS should not be empty");
}

#[test]
#[allow(deprecated)]
fn test_legacy_document_with_config() {
    let config = Config::builder()
        .viewport(800.0, 600.0)
        .dpi(96.0)
        .default_font("Arial")
        .build()
        .expect("Failed to build config");
    
    let mut doc = Document::with_config(config).expect("Failed to create document with config");
    let pdf = doc.process_html("<p>Test with custom config</p>").expect("Failed to process");
    assert!(!pdf.is_empty(), "PDF with custom config should not be empty");
}

#[test]
#[allow(deprecated)]
fn test_legacy_pipeline_functionality() {
    let mut pipeline = Pipeline::new().expect("Failed to create pipeline");
    
    // Test pipeline processing
    let pdf = pipeline.process("<h1>Pipeline Test</h1>", None).expect("Failed to process");
    assert!(!pdf.is_empty(), "Pipeline PDF should not be empty");
    
    // Test with CSS
    let pdf = pipeline.process(
        "<div>Styled content</div>",
        Some("div { padding: 20px; background: #f0f0f0; }")
    ).expect("Failed to process with CSS");
    assert!(!pdf.is_empty(), "Pipeline PDF with CSS should not be empty");
    
    // Test reset functionality
    pipeline.reset(); // Should not panic
}

#[test]
#[allow(deprecated)]
fn test_legacy_config_builder() {
    let config = LegacyConfigBuilder::new()
        .viewport(1200.0, 800.0)
        .dpi(150.0)
        .default_font("Times New Roman")
        .font_size(14.0)
        .build()
        .expect("Failed to build config");
    
    assert_eq!(config.layout.viewport_width, 1200.0);
    assert_eq!(config.layout.viewport_height, 800.0);
    assert_eq!(config.render.dpi, 150.0);
}

#[test]
#[allow(deprecated)]
fn test_legacy_convenience_functions() {
    // Test simple HTML to PDF
    let pdf = html_to_pdf("<h1>Simple Test</h1>").expect("Failed to convert HTML");
    assert!(!pdf.is_empty(), "Simple HTML PDF should not be empty");
    
    // Test HTML + CSS to PDF
    let pdf = html_css_to_pdf(
        "<h1>Styled Test</h1>",
        "h1 { color: red; text-align: center; }"
    ).expect("Failed to convert HTML + CSS");
    assert!(!pdf.is_empty(), "Styled HTML PDF should not be empty");
}

#[test]
#[allow(deprecated)]
fn test_legacy_embedded_document() {
    // Test basic creation
    let doc = EmbeddedDocument::from_html_css(
        "<h1>Embedded Test</h1>",
        Some("h1 { color: green; }")
    ).expect("Failed to create embedded document");
    
    // Test rendering
    let pdf = doc.render().expect("Failed to render embedded document");
    assert!(!pdf.is_empty(), "Embedded document PDF should not be empty");
    
    // Test validation
    let validation = doc.validate().expect("Failed to validate document");
    assert!(validation.is_valid, "Document should be valid");
    
    // Test metadata
    let metadata = doc.metadata();
    assert!(metadata.html_size > 0, "HTML size should be greater than 0");
    assert!(metadata.has_css, "Document should have CSS");
    assert_eq!(metadata.estimated_pages, 1);
}

#[test]
#[allow(deprecated)]
fn test_legacy_embedded_document_builder() {
    let doc = EmbeddedDocumentBuilder::new()
        .html("<div><h1>Builder Test</h1><p>Content here</p></div>")
        .css("h1 { color: blue; } p { margin: 10px; }")
        .viewport(900.0, 700.0)
        .font_family("Helvetica")
        .font_size(16.0)
        .margins(36.0, 36.0, 36.0, 36.0)
        .validate(true)
        .validation_level(ValidationLevel::Strict)
        .build()
        .expect("Failed to build embedded document");
    
    let pdf = doc.render().expect("Failed to render built document");
    assert!(!pdf.is_empty(), "Built document PDF should not be empty");
    
    let metadata = doc.metadata();
    assert_eq!(metadata.viewport.width, 900.0);
    assert_eq!(metadata.viewport.height, 700.0);
    assert_eq!(metadata.font_family, "Helvetica");
}

#[test]
#[allow(deprecated)]
fn test_legacy_embedded_validation() {
    // Test with empty HTML (should fail validation)
    let doc = EmbeddedDocument::from_html_css("", None)
        .expect("Failed to create document with empty HTML");
    
    let validation = doc.validate().expect("Failed to validate");
    assert!(!validation.is_valid, "Empty HTML should not be valid");
    assert!(!validation.issues.is_empty(), "Should have validation issues");
    
    // Test with invalid HTML
    let doc = EmbeddedDocument::from_html_css("Not HTML content", None)
        .expect("Failed to create document");
    
    let validation = doc.validate().expect("Failed to validate");
    assert!(!validation.issues.is_empty(), "Should have warnings for invalid HTML");
}

#[test]
#[allow(deprecated)]
fn test_legacy_embedded_configuration() {
    let mut doc = EmbeddedDocument::from_html_css("<h1>Config Test</h1>", None)
        .expect("Failed to create document");
    
    // Test viewport setting
    doc.set_viewport(1024.0, 768.0);
    let metadata = doc.metadata();
    assert_eq!(metadata.viewport.width, 1024.0);
    assert_eq!(metadata.viewport.height, 768.0);
    
    // Test font setting
    doc.set_font("Georgia", 18.0);
    let metadata = doc.metadata();
    assert_eq!(metadata.font_family, "Georgia");
    
    // Test validation setting
    doc.set_validation(ValidationLevel::None); // Should not panic
}

#[test]
#[allow(deprecated)]
fn test_legacy_font_manager() {
    let mut font_mgr = FontManager::new().expect("Failed to create font manager");
    
    // Test font loading
    let arial_id = font_mgr.load_font("Arial").expect("Failed to load Arial");
    let times_id = font_mgr.load_font("Times New Roman").expect("Failed to load Times");
    
    assert_ne!(arial_id.0, times_id.0, "Font IDs should be different");
    
    // Test font retrieval
    let arial_info = font_mgr.get_font("Arial").expect("Arial should be loaded");
    assert_eq!(arial_info.id, arial_id);
    assert_eq!(arial_info.family, "Arial");
    
    // Test font listing
    let fonts = font_mgr.list_fonts();
    assert_eq!(fonts.len(), 2, "Should have 2 loaded fonts");
    
    // Test font descriptor creation
    let descriptor = font_mgr.create_descriptor("Helvetica", 700, webpdf::render::text::fonts::FontStyle::Italic);
    assert_eq!(descriptor.family, "Helvetica");
    assert_eq!(descriptor.weight, 700);
    
    // Test cache clearing
    font_mgr.clear_cache(); // Should not panic
}

#[test]
#[allow(deprecated)]
fn test_legacy_typography() {
    let typography = Typography::new()
        .font_family("Georgia")
        .font_size(18.0)
        .line_height(1.6)
        .color(TextColor::Blue)
        .weight(FontWeight::Bold);
    
    assert_eq!(typography.font_family, "Georgia");
    assert_eq!(typography.font_size, 18.0);
    assert_eq!(typography.line_height, 1.6);
    assert_eq!(typography.weight, FontWeight::Bold);
    
    // Test CSS generation
    let css = typography.to_css();
    assert!(css.contains("Georgia"), "CSS should contain font family");
    assert!(css.contains("18pt"), "CSS should contain font size");
    assert!(css.contains("1.6"), "CSS should contain line height");
    assert!(css.contains("blue"), "CSS should contain color");
    assert!(css.contains("bold"), "CSS should contain font weight");
}

#[test]
#[allow(deprecated)]
fn test_legacy_text_layout() {
    let font_mgr = FontManager::new().expect("Failed to create font manager");
    
    let mut layout = TextLayout::new("Hello, World! This is a test of text layout functionality.", &font_mgr)
        .expect("Failed to create text layout");
    
    // Test typography setting
    let typography = Typography::new()
        .font_family("Arial")
        .font_size(16.0)
        .line_height(1.4);
    
    layout = layout.typography(typography);
    assert_eq!(layout.typography.font_family, "Arial");
    assert_eq!(layout.typography.font_size, 16.0);
    
    // Test bounds setting
    let bounds = TextBounds::new(300.0).with_height(200.0);
    layout = layout.bounds(bounds);
    assert_eq!(layout.bounds.width, 300.0);
    assert_eq!(layout.bounds.height, Some(200.0));
    
    // Test metrics calculation
    let metrics = layout.calculate_metrics().expect("Failed to calculate metrics");
    assert!(metrics.width > 0.0, "Text width should be positive");
    assert!(metrics.height > 0.0, "Text height should be positive");
    assert!(metrics.char_count > 0, "Character count should be positive");
    assert!(metrics.line_count > 0, "Line count should be positive");
    assert!(metrics.baseline > 0.0, "Baseline should be positive");
    
    // Metrics are already calculated and tested above
}

#[test]
#[allow(deprecated)]
fn test_legacy_text_color() {
    // Test predefined colors
    assert_eq!(TextColor::Black.to_css(), "black");
    assert_eq!(TextColor::White.to_css(), "white");
    assert_eq!(TextColor::Red.to_css(), "red");
    assert_eq!(TextColor::Green.to_css(), "green");
    assert_eq!(TextColor::Blue.to_css(), "blue");
    
    // Test custom colors
    let custom_rgb = TextColor::Custom(255, 128, 0, 255);
    assert_eq!(custom_rgb.to_css(), "rgb(255, 128, 0)");
    
    let custom_rgba = TextColor::Custom(255, 0, 0, 128);
    assert!(custom_rgba.to_css().starts_with("rgba(255, 0, 0,"));
    
    // Test TextBrush conversion
    let brush = TextColor::Red.to_text_brush();
    assert_eq!(brush.color, [255, 0, 0, 255]);
}

#[test]
#[allow(deprecated)]
fn test_legacy_font_weight_and_variant() {
    // Test font weight
    assert_eq!(FontWeight::Normal.to_css(), "normal");
    assert_eq!(FontWeight::Bold.to_css(), "bold");
    assert_eq!(FontWeight::Light.to_css(), "300");
    assert_eq!(FontWeight::ExtraBold.to_css(), "800");
    
    assert_eq!(FontWeight::Normal.to_numeric(), 400);
    assert_eq!(FontWeight::Bold.to_numeric(), 700);
    
    // Test font variant
    assert_eq!(FontVariant::Normal.to_css(), "normal");
    assert_eq!(FontVariant::Italic.to_css(), "italic");
    assert_eq!(FontVariant::Oblique.to_css(), "oblique");
}

#[test]
#[allow(deprecated)]
fn test_legacy_text_bounds() {
    let bounds = TextBounds::new(400.0);
    assert_eq!(bounds.width, 400.0);
    assert_eq!(bounds.height, None);
    
    let bounded = bounds.with_height(300.0);
    assert_eq!(bounded.width, 400.0);
    assert_eq!(bounded.height, Some(300.0));
    
    // Test clamping
    let clamped = TextBounds::new(50000.0); // Should be clamped to max
    assert!(clamped.width <= 10000.0);
    
    let min_clamped = TextBounds::new(1.0); // Should be clamped to min
    assert!(min_clamped.width >= 10.0);
}

#[test]
#[allow(deprecated)]
fn test_legacy_api_error_handling() {
    // Test document with invalid operations
    let mut doc = Document::new().expect("Failed to create document");
    
    // Setting viewport after creation should fail in legacy API
    let result = doc.set_viewport(800.0, 600.0);
    assert!(result.is_err(), "Setting viewport after creation should fail");
    
    // Test embedded document builder with missing HTML
    let result = EmbeddedDocumentBuilder::new().build();
    assert!(result.is_err(), "Building without HTML should fail");
    
    // Test font manager with invalid operations should still work gracefully
    let mut font_mgr = FontManager::new().expect("Failed to create font manager");
    let non_existent = font_mgr.get_font("NonExistentFont");
    assert!(non_existent.is_none(), "Non-existent font should return None");
}

#[test]
#[allow(deprecated)]
fn test_legacy_backward_compatibility() {
    // This test ensures that legacy code patterns still work
    
    // Pattern 1: Simple document processing
    let mut doc = Document::new().unwrap();
    let _pdf = doc.process_html("<h1>Test</h1>").unwrap();
    
    // Pattern 2: Pipeline processing
    let mut pipeline = Pipeline::new().unwrap();
    let _pdf = pipeline.process("<p>Test</p>", Some("p { color: red; }")).unwrap();
    
    // Pattern 3: Embedded document with validation
    let embedded = EmbeddedDocumentBuilder::new()
        .html("<div>Test</div>")
        .css("div { margin: 10px; }")
        .validate(true)
        .build()
        .unwrap();
    let _pdf = embedded.render().unwrap();
    let validation = embedded.validate().unwrap();
    assert!(validation.is_valid);
    
    // Pattern 4: Font management and text layout
    let mut font_mgr = FontManager::new().unwrap();
    let _font_id = font_mgr.load_font("Arial").unwrap();
    
    let mut layout = TextLayout::new("Sample text", &font_mgr).unwrap();
    let _metrics = layout.calculate_metrics().unwrap();
    
    // Pattern 5: Typography styling
    let typography = Typography::new()
        .font_family("Times New Roman")
        .font_size(12.0)
        .color(TextColor::Black)
        .weight(FontWeight::Normal);
    let _css = typography.to_css();
}

#[test]
#[allow(deprecated)]
fn test_legacy_performance_characteristics() {
    // Ensure legacy APIs don't have performance regressions
    use std::time::Instant;
    
    let start = Instant::now();
    
    // Test multiple document creations
    for _ in 0..10 {
        let mut doc = Document::new().expect("Failed to create document");
        let _pdf = doc.process_html("<p>Performance test</p>").expect("Failed to process");
    }
    
    let duration = start.elapsed();
    assert!(duration.as_secs() < 5, "Legacy API should be reasonably fast");
    
    // Test font manager performance
    let start = Instant::now();
    let mut font_mgr = FontManager::new().expect("Failed to create font manager");
    
    for font in &["Arial", "Times New Roman", "Helvetica", "Georgia", "Verdana"] {
        let _id = font_mgr.load_font(font).expect("Failed to load font");
    }
    
    let duration = start.elapsed();
    assert!(duration.as_millis() < 1000, "Font loading should be fast");
}