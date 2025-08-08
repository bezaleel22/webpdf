//! # API Validation Tests
//!
//! Tests for validating all public APIs for consistency, usability, and error handling.
//! Ensures that the WebPDF API is intuitive and behaves correctly across all use cases.

mod test_utils;

use test_utils::*;
use webpdf::*;
use std::time::Duration;

/// Test DocumentProcessor API consistency
#[test]
fn test_document_processor_api() {
    // Test basic creation
    let processor_result = DocumentProcessor::new();
    assert!(processor_result.is_ok(), "DocumentProcessor::new() should succeed");
    
    let mut processor = processor_result.unwrap();
    
    // Test basic HTML processing
    let simple_html = "<html><body><h1>Test</h1></body></html>";
    let result = processor.html_to_pdf(simple_html);
    assert!(result.is_ok(), "html_to_pdf should succeed with valid HTML");
    
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
    
    // Test HTML + CSS processing
    let css = "h1 { color: red; }";
    let result = processor.html_css_to_pdf(simple_html, css);
    assert!(result.is_ok(), "html_css_to_pdf should succeed");
    
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
}

/// Test DocumentProcessor with custom configuration
#[test]
fn test_document_processor_with_config() {
    let config = create_test_config(1024.0, 768.0, 150.0);
    let processor_result = DocumentProcessor::with_config(config);
    assert!(processor_result.is_ok(), "DocumentProcessor::with_config should succeed");
    
    let mut processor = processor_result.unwrap();
    let html = "<html><body><h1>Config Test</h1></body></html>";
    
    let result = processor.html_to_pdf(html);
    assert!(result.is_ok(), "Processing with custom config should succeed");
    
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
}

/// Test DocumentBuilder fluent API
#[test]
fn test_document_builder_fluent_api() {
    let html = "<html><body><h1>Builder Test</h1></body></html>";
    let css = "h1 { color: blue; font-size: 24px; }";
    
    // Test builder pattern
    let result = DocumentBuilder::new()
        .html(html)
        .css(css)
        .viewport(layout::Viewport::new(800.0, 600.0))
        .font_family("Arial")
        .font_size(14.0)
        .margin(20.0)
        .dpi(96.0)
        .build();
    
    assert!(result.is_ok(), "DocumentBuilder should succeed with valid input");
    
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
}

/// Test DocumentBuilder method chaining
#[test]
fn test_document_builder_method_chaining() {
    let html = "<html><body><div>Method chaining test</div></body></html>";
    
    // Test various combinations of method chaining
    let result1 = DocumentBuilder::new()
        .html(html)
        .font_family("Times")
        .font_size(12.0)
        .build();
    assert!(result1.is_ok(), "Builder with font settings should work");
    
    let result2 = DocumentBuilder::new()
        .html(html)
        .viewport(layout::Viewport::new(1024.0, 768.0))
        .margin(30.0)
        .build();
    assert!(result2.is_ok(), "Builder with layout settings should work");
    
    let result3 = DocumentBuilder::new()
        .html(html)
        .dpi(150.0)
        .build();
    assert!(result3.is_ok(), "Builder with render settings should work");
}

/// Test Config builder API
#[test]
fn test_config_builder_api() {
    // Test default config
    let default_config = Config::default();
    assert!(default_config.layout.viewport_width > 0.0, "Default viewport width should be positive");
    assert!(default_config.layout.viewport_height > 0.0, "Default viewport height should be positive");
    assert!(default_config.render.dpi > 0.0, "Default DPI should be positive");
    
    // Test config builder
    let builder_result = Config::builder()
        .viewport(1920.0, 1080.0)
        .dpi(300.0)
        .default_font("Helvetica")
        .font_size(16.0)
        .build();
    
    assert!(builder_result.is_ok(), "Config builder should succeed with valid values");
    
    let config = builder_result.unwrap();
    assert_eq!(config.layout.viewport_width, 1920.0);
    assert_eq!(config.layout.viewport_height, 1080.0);
    assert_eq!(config.render.dpi, 300.0);
}

/// Test error handling consistency across APIs
#[test]
fn test_api_error_handling() {
    // Test invalid HTML
    let mut processor = DocumentProcessor::new().unwrap();
    let invalid_html = "";
    let result = processor.html_to_pdf(invalid_html);
    
    // Should either succeed with recovery or fail gracefully
    match result {
        Ok(_) => {
            // Recovery succeeded - this is acceptable
        }
        Err(error) => {
            // Should be a proper WebPdfError
            assert!(!error.to_string().is_empty(), "Error should have a message");
        }
    }
    
    // Test invalid CSS with valid HTML
    let valid_html = "<html><body><h1>Test</h1></body></html>";
    let invalid_css = "invalid css syntax }{";
    let result = processor.html_css_to_pdf(valid_html, invalid_css);
    
    // Should either succeed with recovery or fail gracefully
    match result {
        Ok(_) => {
            // CSS error recovery succeeded
        }
        Err(error) => {
            assert!(!error.to_string().is_empty(), "CSS error should have a message");
        }
    }
}

/// Test API parameter validation
#[test]
fn test_api_parameter_validation() {
    // Test Config builder with invalid values
    let invalid_viewport = Config::builder()
        .viewport(-100.0, -100.0)
        .build();
    
    // Should handle invalid viewport gracefully
    // (Either reject it or clamp to valid values)
    match invalid_viewport {
        Ok(config) => {
            // Values should be clamped to valid range
            assert!(config.layout.viewport_width >= 0.0, "Viewport width should be non-negative");
            assert!(config.layout.viewport_height >= 0.0, "Viewport height should be non-negative");
        }
        Err(_) => {
            // Rejection is also acceptable
        }
    }
    
    // Test invalid DPI
    let invalid_dpi = Config::builder()
        .dpi(-50.0)
        .build();
    
    match invalid_dpi {
        Ok(config) => {
            assert!(config.render.dpi > 0.0, "DPI should be positive");
        }
        Err(_) => {
            // Rejection is acceptable
        }
    }
}

/// Test API consistency across different input types
#[test]
fn test_api_input_consistency() {
    let mut processor = DocumentProcessor::new().unwrap();
    
    // Test with different HTML document types
    let html_documents = vec![
        ("minimal", "<html><body>Test</body></html>"),
        ("doctype", "<!DOCTYPE html><html><body>Test</body></html>"),
        ("with_head", "<html><head><title>Test</title></head><body>Test</body></html>"),
        ("unicode", "<html><body><h1>测试 Test تست</h1></body></html>"),
    ];
    
    for (name, html) in html_documents {
        let result = processor.html_to_pdf(html);
        assert!(result.is_ok(), "HTML document '{}' should process successfully", name);
        
        let pdf_data = result.unwrap();
        TestAssertions::assert_valid_pdf(&pdf_data);
    }
}

/// Test API thread safety (basic check)
#[test]
fn test_api_thread_safety() {
    use std::sync::Arc;
    use std::thread;
    
    let html = "<html><body><h1>Thread Safety Test</h1></body></html>";
    let html = Arc::new(html.to_string());
    
    let handles: Vec<_> = (0..4).map(|i| {
        let html_clone = Arc::clone(&html);
        thread::spawn(move || {
            let mut processor = DocumentProcessor::new().unwrap();
            let result = processor.html_to_pdf(&html_clone);
            assert!(result.is_ok(), "Thread {} should process successfully", i);
            result.unwrap()
        })
    }).collect();
    
    for handle in handles {
        let pdf_data = handle.join().unwrap();
        TestAssertions::assert_valid_pdf(&pdf_data);
    }
}

/// Test API memory management
#[test]
fn test_api_memory_management() {
    let mut processor = DocumentProcessor::new().unwrap();
    let html = "<html><body><h1>Memory Test</h1></body></html>";
    
    // Process multiple documents to test memory cleanup
    for i in 0..10 {
        let html_with_content = format!("<html><body><h1>Document {}</h1><p>Content for document {}</p></body></html>", i, i);
        let result = processor.html_to_pdf(&html_with_content);
        assert!(result.is_ok(), "Document {} should process successfully", i);
        
        let pdf_data = result.unwrap();
        TestAssertions::assert_valid_pdf(&pdf_data);
    }
    
    // Verify processor is still functional
    let final_result = processor.html_to_pdf(html);
    assert!(final_result.is_ok(), "Processor should still work after multiple documents");
}

/// Test API with edge cases
#[test]
fn test_api_edge_cases() {
    let mut processor = DocumentProcessor::new().unwrap();
    
    // Test very small HTML
    let tiny_html = "<h1>X</h1>";
    let result = processor.html_to_pdf(tiny_html);
    assert!(result.is_ok(), "Tiny HTML should process");
    
    // Test HTML with only whitespace content
    let whitespace_html = "<html><body>   \n\t   </body></html>";
    let result = processor.html_to_pdf(whitespace_html);
    assert!(result.is_ok(), "Whitespace-only HTML should process");
    
    // Test HTML with special characters
    let special_chars_html = r#"<html><body><p>&lt;&gt;&amp;"'</p></body></html>"#;
    let result = processor.html_to_pdf(special_chars_html);
    assert!(result.is_ok(), "HTML with special characters should process");
    
    // Test HTML with nested elements
    let nested_html = "<html><body><div><div><div><p>Deeply nested</p></div></div></div></body></html>";
    let result = processor.html_to_pdf(nested_html);
    assert!(result.is_ok(), "Deeply nested HTML should process");
}

/// Test API documentation examples
#[test]
fn test_api_documentation_examples() {
    // Test examples that would appear in documentation
    
    // Basic usage example
    let mut processor = DocumentProcessor::new().unwrap();
    let pdf_bytes = processor.html_to_pdf("<h1>Hello, PDF!</h1>").unwrap();
    TestAssertions::assert_valid_pdf(&pdf_bytes);
    
    // Configuration example
    let config = Config::builder()
        .viewport(800.0, 600.0)
        .dpi(150.0)
        .default_font("Arial")
        .build()
        .unwrap();
    
    let mut processor = DocumentProcessor::with_config(config).unwrap();
    let pdf_bytes = processor.html_to_pdf("<h1>Configured PDF</h1>").unwrap();
    TestAssertions::assert_valid_pdf(&pdf_bytes);
    
    // Builder pattern example
    let pdf_bytes = DocumentBuilder::new()
        .html("<h1>Builder PDF</h1>")
        .css("h1 { color: blue; }")
        .font_size(16.0)
        .margin(20.0)
        .build()
        .unwrap();
    TestAssertions::assert_valid_pdf(&pdf_bytes);
}

/// Test API performance characteristics
#[test]
fn test_api_performance_characteristics() {
    let html = "<html><body><h1>Performance Test</h1></body></html>";
    
    // Test that API calls complete within reasonable time
    let start = std::time::Instant::now();
    
    let mut processor = DocumentProcessor::new().unwrap();
    let result = processor.html_to_pdf(html);
    
    let duration = start.elapsed();
    
    assert!(result.is_ok(), "Performance test should succeed");
    assert!(
        duration < Duration::from_secs(5),
        "API call should complete within 5 seconds, took {:?}",
        duration
    );
    
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
}

/// Test API backward compatibility patterns
#[test]
fn test_api_backward_compatibility() {
    // Test that basic usage patterns remain stable
    
    // Pattern 1: Simple creation and usage
    let mut processor = DocumentProcessor::new().unwrap();
    let result = processor.html_to_pdf("<h1>Test</h1>");
    assert!(result.is_ok(), "Basic usage pattern should remain stable");
    
    // Pattern 2: Configuration-based creation
    let config = Config::default();
    let processor = DocumentProcessor::with_config(config);
    assert!(processor.is_ok(), "Config-based creation should remain stable");
    
    // Pattern 3: Builder pattern
    let result = DocumentBuilder::new()
        .html("<h1>Test</h1>")
        .build();
    assert!(result.is_ok(), "Builder pattern should remain stable");
}

/// Test API error recovery mechanisms
#[test]
fn test_api_error_recovery() {
    let mut processor = DocumentProcessor::new().unwrap();
    
    // Test recovery from malformed input
    let malformed_inputs = vec![
        "<html><body><p>Unclosed paragraph<div>Nested",
        "<html><head><title>Missing close</head><body>Content</body>",
        "<invalid-tag>Content</invalid-tag>",
    ];
    
    for input in malformed_inputs {
        let result = processor.html_to_pdf(input);
        
        // Should either recover successfully or fail gracefully
        match result {
            Ok(pdf_data) => {
                TestAssertions::assert_valid_pdf(&pdf_data);
            }
            Err(error) => {
                // Error should be informative
                assert!(!error.to_string().is_empty(), "Error should have description");
            }
        }
    }
    
    // Verify processor is still functional after error conditions
    let valid_html = "<html><body><h1>Recovery Test</h1></body></html>";
    let result = processor.html_to_pdf(valid_html);
    assert!(result.is_ok(), "Processor should recover and work normally");
}

/// Test API resource management
#[test]
fn test_api_resource_management() {
    // Test that resources are properly managed
    
    let html = "<html><body><h1>Resource Test</h1></body></html>";
    
    // Create and drop multiple processors
    for _ in 0..5 {
        let mut processor = DocumentProcessor::new().unwrap();
        let result = processor.html_to_pdf(html);
        assert!(result.is_ok(), "Each processor instance should work");
        
        // Processor goes out of scope and should clean up resources
    }
    
    // Create a final processor to ensure resources are available
    let mut final_processor = DocumentProcessor::new().unwrap();
    let result = final_processor.html_to_pdf(html);
    assert!(result.is_ok(), "Final processor should work after others are dropped");
}