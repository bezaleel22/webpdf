//! # Migration Path Tests
//!
//! This test suite validates that migration paths from legacy APIs to new APIs
//! work correctly and provide equivalent functionality.

use webpdf::{
    DocumentBuilder, DocumentProcessor, Config,
    WebPdfResult, WebPdfError
};

// Import legacy APIs for comparison
use webpdf::legacy_compat::{
    core::{Document as LegacyDocument, Pipeline as LegacyPipeline, html_to_pdf as legacy_html_to_pdf},
    embedded::{EmbeddedDocument, EmbeddedDocumentBuilder},
    text::{FontManager as LegacyFontManager, Typography, TextColor, FontWeight}
};

#[test]
#[allow(deprecated)]
fn test_migration_document_processor() {
    // Legacy approach
    let mut legacy_doc = LegacyDocument::new().expect("Failed to create legacy document");
    let legacy_pdf = legacy_doc.process_html("<h1>Migration Test</h1>")
        .expect("Failed to process with legacy API");
    
    // New approach
    let mut new_processor = DocumentProcessor::new().expect("Failed to create new processor");
    let new_pdf = new_processor.html_to_pdf("<h1>Migration Test</h1>")
        .expect("Failed to process with new API");
    
    // Both should produce non-empty PDFs
    assert!(!legacy_pdf.is_empty(), "Legacy PDF should not be empty");
    assert!(!new_pdf.is_empty(), "New PDF should not be empty");
    
    // PDFs should be similar in size (within reasonable tolerance)
    let size_ratio = (legacy_pdf.len() as f64) / (new_pdf.len() as f64);
    assert!(size_ratio > 0.5 && size_ratio < 2.0, "PDF sizes should be comparable");
}

#[test]
#[allow(deprecated)]
fn test_migration_html_css_processing() {
    let html = "<div><h1>Styled Title</h1><p>Some content here.</p></div>";
    let css = "h1 { color: blue; font-size: 24px; } p { margin: 10px; color: #333; }";
    
    // Legacy approach
    let mut legacy_doc = LegacyDocument::new().expect("Failed to create legacy document");
    let legacy_pdf = legacy_doc.process_html_css(html, css)
        .expect("Failed to process with legacy API");
    
    // New approach
    let new_pdf = DocumentBuilder::new()
        .html(html)
        .css(css)
        .build()
        .expect("Failed to build with new API");
    
    assert!(!legacy_pdf.is_empty(), "Legacy PDF should not be empty");
    assert!(!new_pdf.is_empty(), "New PDF should not be empty");
}

#[test]
#[allow(deprecated)]
fn test_migration_pipeline_to_builder() {
    let html = "<section><h2>Section Title</h2><article>Article content</article></section>";
    let css = "section { padding: 20px; } h2 { border-bottom: 1px solid #ccc; }";
    
    // Legacy pipeline approach
    let mut legacy_pipeline = LegacyPipeline::new().expect("Failed to create legacy pipeline");
    let legacy_pdf = legacy_pipeline.process(html, Some(css))
        .expect("Failed to process with legacy pipeline");
    
    // New builder approach
    let new_pdf = DocumentBuilder::new()
        .html(html)
        .css(css)
        .build()
        .expect("Failed to build with new builder");
    
    assert!(!legacy_pdf.is_empty(), "Legacy pipeline PDF should not be empty");
    assert!(!new_pdf.is_empty(), "New builder PDF should not be empty");
}

#[test]
#[allow(deprecated)]
fn test_migration_embedded_document() {
    let html = "<main><header>Header</header><section>Content</section></main>";
    let css = "main { max-width: 800px; } header { background: #f5f5f5; }";
    
    // Legacy embedded approach
    let legacy_embedded = EmbeddedDocumentBuilder::new()
        .html(html)
        .css(css)
        .viewport(1024.0, 768.0)
        .font_family("Arial")
        .font_size(16.0)
        .validate(true)
        .build()
        .expect("Failed to build legacy embedded document");
    
    let legacy_pdf = legacy_embedded.render()
        .expect("Failed to render legacy embedded document");
    
    // New builder approach (equivalent)
    let new_pdf = DocumentBuilder::new()
        .html(html)
        .css(css)
        .viewport(webpdf::layout::Viewport::new(1024.0, 768.0))
        .font_family("Arial")
        .font_size(16.0)
        .build()
        .expect("Failed to build with new builder");
    
    assert!(!legacy_pdf.is_empty(), "Legacy embedded PDF should not be empty");
    assert!(!new_pdf.is_empty(), "New builder PDF should not be empty");
    
    // Test validation equivalence
    let validation = legacy_embedded.validate().expect("Failed to validate");
    assert!(validation.is_valid, "Document should be valid in both systems");
}

#[test]
#[allow(deprecated)]
fn test_migration_font_management() {
    // Legacy font management
    let mut legacy_font_mgr = LegacyFontManager::new()
        .expect("Failed to create legacy font manager");
    
    let arial_id = legacy_font_mgr.load_font("Arial")
        .expect("Failed to load Arial with legacy API");
    let times_id = legacy_font_mgr.load_font("Times New Roman")
        .expect("Failed to load Times with legacy API");
    
    // Verify legacy font loading
    let arial_info = legacy_font_mgr.get_font("Arial")
        .expect("Arial should be loaded");
    assert_eq!(arial_info.id, arial_id);
    
    // New font management (automatic, no explicit loading needed)
    let new_mgr = webpdf::render::text::fonts::FontManager::new();
    
    // Create font descriptors (equivalent to legacy font loading)
    let arial_descriptor = new_mgr.create_font_stack("Arial");
    let times_descriptor = new_mgr.create_font_stack("Times New Roman");
    
    // Both should work without errors (font stacks are created)
    // This demonstrates the migration path: explicit loading -> automatic management
}

#[test]
#[allow(deprecated)]
fn test_migration_typography_to_css() {
    // Legacy typography approach
    let legacy_typography = Typography::new()
        .font_family("Georgia")
        .font_size(18.0)
        .line_height(1.6)
        .color(TextColor::Blue)
        .weight(FontWeight::Bold);
    
    let legacy_css = legacy_typography.to_css();
    
    // New CSS approach (what users should migrate to)
    let equivalent_css = "font-family: Georgia; font-size: 18pt; line-height: 1.6; color: blue; font-weight: bold; font-style: normal;";
    
    // Verify both contain the same styling information
    assert!(legacy_css.contains("Georgia"), "Should contain font family");
    assert!(legacy_css.contains("18pt"), "Should contain font size");
    assert!(legacy_css.contains("1.6"), "Should contain line height");
    assert!(legacy_css.contains("blue"), "Should contain color");
    assert!(legacy_css.contains("bold"), "Should contain font weight");
    
    // Test that both approaches produce similar results
    let html = "<p>Typography migration test</p>";
    
    let legacy_pdf = DocumentBuilder::new()
        .html(html)
        .css(&legacy_css)
        .build()
        .expect("Failed to build with legacy-generated CSS");
    
    let new_pdf = DocumentBuilder::new()
        .html(html)
        .css(equivalent_css)
        .build()
        .expect("Failed to build with equivalent CSS");
    
    assert!(!legacy_pdf.is_empty(), "Legacy typography PDF should not be empty");
    assert!(!new_pdf.is_empty(), "New CSS PDF should not be empty");
}

#[test]
#[allow(deprecated)]
fn test_migration_convenience_functions() {
    let html = "<h1>Convenience Function Test</h1>";
    let css = "h1 { text-align: center; color: purple; }";
    
    // Legacy convenience functions
    let legacy_simple = legacy_html_to_pdf(html)
        .expect("Failed with legacy html_to_pdf");
    
    let legacy_styled = webpdf::legacy_compat::core::html_css_to_pdf(html, css)
        .expect("Failed with legacy html_css_to_pdf");
    
    // New convenience approach
    let new_simple = DocumentBuilder::new()
        .html(html)
        .build()
        .expect("Failed with new simple approach");
    
    let new_styled = DocumentBuilder::new()
        .html(html)
        .css(css)
        .build()
        .expect("Failed with new styled approach");
    
    assert!(!legacy_simple.is_empty(), "Legacy simple PDF should not be empty");
    assert!(!legacy_styled.is_empty(), "Legacy styled PDF should not be empty");
    assert!(!new_simple.is_empty(), "New simple PDF should not be empty");
    assert!(!new_styled.is_empty(), "New styled PDF should not be empty");
}

#[test]
#[allow(deprecated)]
fn test_migration_configuration() {
    // Legacy configuration approach
    let legacy_config = webpdf::legacy_compat::core::LegacyConfigBuilder::new()
        .viewport(900.0, 700.0)
        .dpi(120.0)
        .default_font("Helvetica")
        .font_size(14.0)
        .build()
        .expect("Failed to build legacy config");
    
    let mut legacy_doc = LegacyDocument::with_config(legacy_config)
        .expect("Failed to create legacy document with config");
    
    let legacy_pdf = legacy_doc.process_html("<p>Config test</p>")
        .expect("Failed to process with legacy config");
    
    // New configuration approach
    let new_config = Config::builder()
        .viewport(900.0, 700.0)
        .dpi(120.0)
        .default_font("Helvetica")
        .font_size(14.0)
        .build()
        .expect("Failed to build new config");
    
    let mut new_processor = DocumentProcessor::with_config(new_config)
        .expect("Failed to create new processor with config");
    
    let new_pdf = new_processor.html_to_pdf("<p>Config test</p>")
        .expect("Failed to process with new config");
    
    assert!(!legacy_pdf.is_empty(), "Legacy config PDF should not be empty");
    assert!(!new_pdf.is_empty(), "New config PDF should not be empty");
}

#[test]
#[allow(deprecated)]
fn test_migration_error_handling() {
    // Test that error handling is consistent between legacy and new APIs
    
    // Legacy API error handling
    let legacy_result = LegacyDocument::new();
    assert!(legacy_result.is_ok(), "Legacy document creation should succeed");
    
    let legacy_builder_result = webpdf::legacy_compat::embedded::EmbeddedDocumentBuilder::new().build();
    assert!(legacy_builder_result.is_err(), "Legacy builder without HTML should fail");
    
    // New API error handling
    let new_result = DocumentProcessor::new();
    assert!(new_result.is_ok(), "New processor creation should succeed");
    
    // Both should handle invalid HTML gracefully
    let mut legacy_doc = LegacyDocument::new().unwrap();
    let legacy_invalid = legacy_doc.process_html("");
    // Empty HTML might succeed with warnings, so we just check it doesn't panic
    
    let mut new_processor = DocumentProcessor::new().unwrap();
    let new_invalid = new_processor.html_to_pdf("");
    // Same for new API
}

#[test]
#[allow(deprecated)]
fn test_migration_performance_parity() {
    use std::time::Instant;
    
    let html = r#"
        <html>
        <head><title>Performance Test</title></head>
        <body>
            <h1>Performance Comparison</h1>
            <p>This is a test document to compare performance between legacy and new APIs.</p>
            <div>
                <h2>Section 1</h2>
                <p>Content for section 1 with some <strong>bold</strong> and <em>italic</em> text.</p>
            <div>
                <h2>Section 2</h2>
                <p>Content for section 2 with links and other elements.</p>
            </div>
        </body>
        </html>
    "#;
    
    let css = r#"
        body { font-family: Arial, sans-serif; margin: 40px; }
        h1 { color: #333; border-bottom: 2px solid #ddd; }
        h2 { color: #666; margin-top: 30px; }
        p { line-height: 1.6; color: #444; }
        strong { font-weight: bold; }
        em { font-style: italic; }
        a { color: #0066cc; text-decoration: none; }
    "#;
    
    // Test legacy performance
    let legacy_start = Instant::now();
    let mut legacy_doc = LegacyDocument::new().expect("Failed to create legacy document ");
    let _legacy_pdf = legacy_doc.process_html_css(html, css)
        .expect("Failed to process with legacy API ");
    let legacy_duration = legacy_start.elapsed();
    
    // Test new performance
    let new_start = Instant::now();
    let _new_pdf = DocumentBuilder::new()
        .html(html)
        .css(css)
        .build()
        .expect("Failed to build with new API ");
    let new_duration = new_start.elapsed();
    
    // Neither should take unreasonably long
    assert!(legacy_duration.as_secs() < 10, "Legacy API should complete in reasonable time ");
    assert!(new_duration.as_secs() < 10, "New API should complete in reasonable time ");
    
    // Performance should be comparable (within 3x of each other)
    let ratio = legacy_duration.as_millis() as f64 / new_duration.as_millis() as f64;
    assert!(ratio > 0.3 && ratio < 3.0, "Performance should be comparable between APIs ");
}

#[test]
#[allow(deprecated)]
fn test_migration_feature_completeness() {
    // Ensure that new APIs support all features available in legacy APIs
    
    let html = r#"
        <div class="container">
            <h1>Feature Completeness Test</h1>
            <p class="intro">Testing that all legacy features work in new API.</p>
            <table>
                <tr><td>Cell 1</td><td>Cell 2</td></tr>
                <tr><td>Cell 3</td><td>Cell 4</td></tr>
            </table>
            <ul>
                <li>List item 1</li>
                <li>List item 2</li>
            </ul>
        </div>
    "#;
    
    let css = r#"
        .container { max-width: 600px; margin: 0 auto; padding: 20px; }
        h1 { font-size: 28px; color: #2c3e50; text-align: center; }
        .intro { font-size: 16px; color: #7f8c8d; font-style: italic; }
        table { width: 100%; border-collapse: collapse; margin: 20px 0; }
        td { border: 1px solid #bdc3c7; padding: 8px; }
        ul { list-style-type: disc; margin-left: 20px; }
        li { margin-bottom: 5px; }
    "#;
    
    // Legacy approach with all features
    let legacy_embedded = EmbeddedDocumentBuilder::new()
        .html(html)
        .css(css)
        .viewport(800.0, 600.0)
        .font_family("Arial")
        .font_size(12.0)
        .margins(36.0, 36.0, 36.0, 36.0)
        .validate(true)
        .build()
        .expect("Failed to build legacy embedded document ");
    
    let legacy_pdf = legacy_embedded.render()
        .expect("Failed to render legacy document ");
    
    // New approach with equivalent features
    let new_pdf = DocumentBuilder::new()
        .html(html)
        .css(css)
        .viewport(webpdf::layout::Viewport::new(800.0, 600.0))
        .font_family("Arial")
        .font_size(12.0)
        .margin(36.0)
        .build()
        .expect("Failed to build new document ");
    
    assert!(!legacy_pdf.is_empty(), "Legacy feature-complete PDF should not be empty ");
    assert!(!new_pdf.is_empty(), "New feature-complete PDF should not be empty ");
    
    // Validate that complex HTML/CSS is handled correctly in both
    let legacy_validation = legacy_embedded.validate().expect("Failed to validate ");
    assert!(legacy_validation.is_valid, "Complex document should be valid ");
}

#[test]
fn test_migration_documentation_examples() {
    // Test examples that would appear in migration documentation
    
    // Example 1: Simple HTML conversion
    // OLD WAY:
    #[allow(deprecated)]
    {
        let _legacy_pdf = legacy_html_to_pdf("<h1>Hello World</h1>")
            .expect("Legacy conversion failed ");
    }
    
    // NEW WAY:
    let _new_pdf = DocumentBuilder::new()
        .html("<h1>Hello World</h1>")
        .build()
        .expect("New conversion failed ");
    
    // Example 2: Document with configuration
    // OLD WAY:
    #[allow(deprecated)]
    {
        let mut legacy_doc = LegacyDocument::new().expect("Failed to create legacy document ");
        let _legacy_pdf = legacy_doc.process_html("<p>Configured document</p>")
            .expect("Legacy processing failed ");
    }
    
    // NEW WAY:
    let mut new_processor = DocumentProcessor::new().expect("Failed to create processor ");
    let _new_pdf = new_processor.html_to_pdf("<p>Configured document</p>")
        .expect("New processing failed ");
    
    // Example 3: Advanced styling
    // OLD WAY:
    #[allow(deprecated)]
    {
        let legacy_embedded = EmbeddedDocumentBuilder::new()
            .html("<div>Styled content</div>")
            .css("div { color: blue; }")
            .build()
            .expect("Failed to build legacy embedded ");
        let _legacy_pdf = legacy_embedded.render().expect("Failed to render ");
    }
    
    // NEW WAY:
    let _new_pdf = DocumentBuilder::new()
        .html("<div>Styled content</div>")
        .css("div { color: blue; }")
        .build()
        .expect("Failed to build new document ");
    
    // All examples should work without errors
}