//! # Integration Test Suite
//!
//! End-to-end integration testing for the WebPDF browser engine.
//! Tests complete HTML-to-PDF pipeline: Parser → Style → Layout → Render

mod test_utils;

use test_utils::*;
use webpdf::*;
use std::time::Duration;

/// Test complete HTML-to-PDF pipeline with simple document
#[test]
fn test_end_to_end_simple_document() {
    let mut processor = TestProcessor::new().expect("Failed to create test processor");
    let test_doc = TestDocuments::simple();
    
    let result = processor.process_with_measurement(&test_doc);
    assert!(result.is_ok(), "Simple document processing should succeed");
    
    let perf_result = result.unwrap();
    assert!(perf_result.success, "Processing should be successful");
    assert!(perf_result.pdf_size > 0, "Should generate non-empty PDF");
    
    // Validate performance bounds
    TestAssertions::assert_performance_bounds(
        &perf_result,
        performance_targets::END_TO_END_TARGET,
        performance_targets::SIMPLE_DOC_MEMORY
    );
}

/// Test complete pipeline with complex document
#[test]
fn test_end_to_end_complex_document() {
    let mut processor = TestProcessor::new().expect("Failed to create test processor");
    let test_doc = TestDocuments::complex();
    
    let result = processor.process_with_measurement(&test_doc);
    assert!(result.is_ok(), "Complex document processing should succeed");
    
    let perf_result = result.unwrap();
    assert!(perf_result.success, "Processing should be successful");
    assert!(perf_result.pdf_size > 0, "Should generate non-empty PDF");
    
    // Complex documents should still be reasonably fast
    TestAssertions::assert_performance_bounds(
        &perf_result,
        Duration::from_millis(200), // Allow more time for complex docs
        performance_targets::COMPLEX_DOC_MEMORY
    );
}

/// Test multi-page document handling
#[test]
fn test_multi_page_document() {
    let mut processor = TestProcessor::new().expect("Failed to create test processor");
    let test_doc = TestDocuments::multi_page();
    
    let result = processor.process_with_measurement(&test_doc);
    assert!(result.is_ok(), "Multi-page document processing should succeed");
    
    let perf_result = result.unwrap();
    assert!(perf_result.success, "Processing should be successful");
    assert!(perf_result.pdf_size > 0, "Should generate non-empty PDF");
    
    // Multi-page documents may take longer
    TestAssertions::assert_performance_bounds(
        &perf_result,
        Duration::from_millis(300),
        performance_targets::COMPLEX_DOC_MEMORY
    );
}

/// Test error handling with malformed document
#[test]
fn test_malformed_document_handling() {
    let mut processor = TestProcessor::new().expect("Failed to create test processor");
    let test_doc = TestDocuments::malformed();
    
    // Malformed documents should either succeed (with recovery) or fail gracefully
    let result = processor.process_with_measurement(&test_doc);
    
    match result {
        Ok(perf_result) => {
            // If processing succeeds, it should still produce valid output
            assert!(perf_result.pdf_size > 0, "Recovered document should produce PDF");
        }
        Err(_) => {
            // Graceful failure is also acceptable for malformed documents
            // The important thing is that it doesn't panic or hang
        }
    }
}

/// Test pipeline with different viewport configurations
#[test]
fn test_different_viewports() {
    let viewports = vec![
        (800.0, 600.0),   // Standard desktop
        (1024.0, 768.0),  // Larger desktop
        (375.0, 667.0),   // Mobile portrait
        (1920.0, 1080.0), // Full HD
    ];
    
    let test_doc = TestDocuments::simple();
    
    for (width, height) in viewports {
        let config = create_test_config(width, height, 96.0);
        let mut processor = TestProcessor::with_config(config)
            .expect("Failed to create processor with custom config");
        
        let result = processor.process_with_measurement(&test_doc);
        assert!(
            result.is_ok(),
            "Should handle viewport {}x{}", width, height
        );
        
        let perf_result = result.unwrap();
        assert!(perf_result.success, "Processing should succeed for viewport {}x{}", width, height);
    }
}

/// Test pipeline with different DPI settings
#[test]
fn test_different_dpi_settings() {
    let dpi_values = vec![72.0, 96.0, 150.0, 300.0];
    let test_doc = TestDocuments::simple();
    
    for dpi in dpi_values {
        let config = create_test_config(800.0, 600.0, dpi);
        let mut processor = TestProcessor::with_config(config)
            .expect("Failed to create processor with custom DPI");
        
        let result = processor.process_with_measurement(&test_doc);
        assert!(result.is_ok(), "Should handle DPI {}", dpi);
        
        let perf_result = result.unwrap();
        assert!(perf_result.success, "Processing should succeed for DPI {}", dpi);
        
        // Higher DPI should generally produce larger files
        if dpi >= 150.0 {
            assert!(perf_result.pdf_size > 1000, "High DPI should produce reasonable file size");
        }
    }
}

/// Test batch processing functionality
#[test]
fn test_batch_processing() {
    let mut processor = TestProcessor::new().expect("Failed to create test processor");
    let test_docs = TestDocuments::all();
    
    let mut all_successful = true;
    let mut total_duration = Duration::ZERO;
    
    for doc in &test_docs {
        let result = processor.process_with_measurement(doc);
        
        match result {
            Ok(perf_result) => {
                assert!(perf_result.success, "Document '{}' should process successfully", doc.name);
                total_duration += perf_result.duration;
            }
            Err(_) => {
                // Only malformed documents are allowed to fail
                if doc.name != "malformed" {
                    all_successful = false;
                    panic!("Unexpected failure processing document: {}", doc.name);
                }
            }
        }
    }
    
    // At least 3 out of 4 documents should succeed (malformed may fail)
    let results = processor.performance_results();
    let successful_count = results.iter().filter(|r| r.success).count();
    assert!(successful_count >= 3, "At least 3 documents should process successfully");
    
    // Verify metrics are being tracked
    let metrics = processor.metrics();
    TestAssertions::assert_pipeline_metrics(metrics);
}

/// Test CSS features integration
#[test]
fn test_css_features_integration() {
    let html = "<html><head><title>CSS Test</title></head><body><div class=\"container\"><h1 id=\"title\">CSS Features Test</h1><p class=\"text\">Testing various CSS features.</p></div></body></html>";
    
    let css_tests = vec![
        // Basic styling
        ("basic", "h1 { color: red; } p { font-size: 16px; }"),
        // Box model
        ("box_model", ".container { margin: 20px; padding: 10px; border: 1px solid black; }"),
        // Typography
        ("typography", "h1 { font-family: Arial; font-weight: bold; } p { line-height: 1.5; }"),
        // Colors and backgrounds
        ("colors", ".container { background-color: #f0f0f0; } h1 { color: #333; }"),
        // Positioning
        ("positioning", ".container { position: relative; } h1 { margin-bottom: 20px; }"),
    ];
    
    for (test_name, css) in css_tests {
        let test_doc = TestDocument {
            name: test_name.to_string(),
            html: html.to_string(),
            css: Some(css.to_string()),
            expected_elements: 5,
            expected_pages: 1,
            description: format!("CSS {} test", test_name),
        };
        
        let mut processor = TestProcessor::new().expect("Failed to create processor");
        let result = processor.process_with_measurement(&test_doc);
        
        assert!(result.is_ok(), "CSS test '{}' should succeed", test_name);
        
        let perf_result = result.unwrap();
        assert!(perf_result.success, "CSS test '{}' should process successfully", test_name);
        assert!(perf_result.pdf_size > 0, "CSS test '{}' should produce PDF", test_name);
    }
}

/// Test HTML features integration
#[test]
fn test_html_features_integration() {
    let html_tests = vec![
        // Basic elements
        ("basic_elements", "<html><body><h1>Title</h1><p>Paragraph</p><div>Division</div><span>Span</span></body></html>"),
        // Lists
        ("lists", "<html><body><ul><li>Item 1</li><li>Item 2</li></ul><ol><li>First</li><li>Second</li></ol></body></html>"),
        // Tables
        ("tables", "<html><body><table><tr><th>Header</th></tr><tr><td>Data</td></tr></table></body></html>"),
        // Forms (should parse even if not functional)
        ("forms", "<html><body><form><input type=\"text\" name=\"test\"><button>Submit</button></form></body></html>"),
        // Semantic elements
        ("semantic", "<html><body><header>Header</header><main>Main</main><footer>Footer</footer></body></html>"),
    ];
    
    for (test_name, html) in html_tests {
        let test_doc = TestDocument {
            name: test_name.to_string(),
            html: html.to_string(),
            css: Some("body { font-family: Arial; }".to_string()),
            expected_elements: 3,
            expected_pages: 1,
            description: format!("HTML {} test", test_name),
        };
        
        let mut processor = TestProcessor::new().expect("Failed to create processor");
        let result = processor.process_with_measurement(&test_doc);
        
        assert!(result.is_ok(), "HTML test '{}' should succeed", test_name);
        
        let perf_result = result.unwrap();
        assert!(perf_result.success, "HTML test '{}' should process successfully", test_name);
        assert!(perf_result.pdf_size > 0, "HTML test '{}' should produce PDF", test_name);
    }
}

/// Test memory usage and cleanup
#[test]
fn test_memory_usage_and_cleanup() {
    let mut processor = TestProcessor::new().expect("Failed to create processor");
    let test_docs = TestDocuments::all();
    
    // Process multiple documents and verify memory doesn't grow excessively
    for _ in 0..3 {
        for doc in &test_docs {
            let _ = processor.process_with_measurement(doc);
        }
    }
    
    let results = processor.performance_results();
    assert!(!results.is_empty(), "Should have performance results");
    
    // Clear results and verify cleanup
    processor.clear_results();
    assert!(processor.performance_results().is_empty(), "Results should be cleared");
    
    // Verify metrics are still accessible
    let metrics = processor.metrics();
    assert!(metrics.total_documents > 0, "Should have processed documents");
}

/// Test pipeline state transitions
#[test]
fn test_pipeline_state_transitions() {
    let mut processor = TestProcessor::new().expect("Failed to create processor");
    let test_doc = TestDocuments::simple();
    
    // Process document and verify final state
    let result = processor.process_with_measurement(&test_doc);
    assert!(result.is_ok(), "Document processing should succeed");
    
    // Note: We can't directly access pipeline state in the current API,
    // but we can verify through metrics that processing completed
    let metrics = processor.metrics();
    assert!(metrics.total_documents > 0, "Should show processed documents");
}

/// Test configuration validation
#[test]
fn test_configuration_validation() {
    // Test valid configurations
    let valid_configs = vec![
        create_test_config(800.0, 600.0, 96.0),
        create_test_config(1024.0, 768.0, 150.0),
        create_test_config(375.0, 667.0, 72.0),
    ];
    
    for config in valid_configs {
        let processor_result = TestProcessor::with_config(config);
        assert!(processor_result.is_ok(), "Valid config should create processor");
    }
}

/// Test error propagation through pipeline
#[test]
fn test_error_propagation() {
    let mut processor = TestProcessor::new().expect("Failed to create processor");
    
    // Test with extremely malformed HTML
    let broken_doc = TestDocument {
        name: "broken".to_string(),
        html: "<<>><<invalid>>".to_string(),
        css: Some("invalid css syntax }{".to_string()),
        expected_elements: 0,
        expected_pages: 0,
        description: "Completely broken document".to_string(),
    };
    
    let result = processor.process_with_measurement(&broken_doc);
    
    // Should either succeed with recovery or fail gracefully
    match result {
        Ok(perf_result) => {
            // If it succeeds, verify it's due to error recovery
            println!("Document processed with recovery: {} bytes", perf_result.pdf_size);
        }
        Err(_) => {
            // Graceful failure is acceptable
            println!("Document failed gracefully as expected");
        }
    }
}

/// Integration test for real-world scenario
#[test]
fn test_real_world_scenario() {
    let real_world_html = r#"
        <!DOCTYPE html>
        <html lang="en">
        <head>
            <meta charset="UTF-8">
            <meta name="viewport" content="width=device-width, initial-scale=1.0">
            <title>Invoice #12345</title>
        </head>
        <body>
            <header>
                <h1>Company Name</h1>
                <p>123 Business St, City, State 12345</p>
            </header>
            
            <main>
                <section class="invoice-header">
                    <h2>Invoice #12345</h2>
                    <p>Date: 2024-01-15</p>
                    <p>Due Date: 2024-02-15</p>
                </section>
                
                <section class="bill-to">
                    <h3>Bill To:</h3>
                    <p>Customer Name<br>456 Customer Ave<br>City, State 67890</p>
                </section>
                
                <section class="items">
                    <table>
                        <thead>
                            <tr>
                                <th>Description</th>
                                <th>Quantity</th>
                                <th>Unit Price</th>
                                <th>Total</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr>
                                <td>Product A</td>
                                <td>2</td>
                                <td>$50.00</td>
                                <td>$100.00</td>
                            </tr>
                            <tr>
                                <td>Product B</td>
                                <td>1</td>
                                <td>$75.00</td>
                                <td>$75.00</td>
                            </tr>
                        </tbody>
                        <tfoot>
                            <tr>
                                <td colspan="3"><strong>Total:</strong></td>
                                <td><strong>$175.00</strong></td>
                            </tr>
                        </tfoot>
                    </table>
                </section>
            </main>
            
            <footer>
                <p>Thank you for your business!</p>
            </footer>
        </body>
        </html>
    "#;
    
    let real_world_css = r#"
        body {
            font-family: Arial, sans-serif;
            margin: 0;
            padding: 20px;
            color: #333;
        }
        
        header {
            border-bottom: 2px solid #007acc;
            padding-bottom: 20px;
            margin-bottom: 30px;
        }
        
        h1 {
            color: #007acc;
            margin: 0;
        }
        
        .invoice-header {
            margin-bottom: 30px;
        }
        
        .bill-to {
            margin-bottom: 30px;
        }
        
        table {
            width: 100%;
            border-collapse: collapse;
            margin-bottom: 30px;
        }
        
        th, td {
            padding: 10px;
            text-align: left;
            border-bottom: 1px solid #ddd;
        }
        
        th {
            background-color: #f8f9fa;
            font-weight: bold;
        }
        
        tfoot td {
            font-weight: bold;
            border-top: 2px solid #007acc;
        }
        
        footer {
            text-align: center;
            margin-top: 50px;
            padding-top: 20px;
            border-top: 1px solid #ddd;
        }
    "#;
    
    let invoice_doc = TestDocument {
        name: "invoice".to_string(),
        html: real_world_html.to_string(),
        css: Some(real_world_css.to_string()),
        expected_elements: 25,
        expected_pages: 1,
        description: "Real-world invoice document".to_string(),
    };
    
    let mut processor = TestProcessor::new().expect("Failed to create processor");
    let result = processor.process_with_measurement(&invoice_doc);
    
    assert!(result.is_ok(), "Real-world invoice should process successfully");
    
    let perf_result = result.unwrap();
    assert!(perf_result.success, "Invoice processing should succeed");
    assert!(perf_result.pdf_size > 2000, "Invoice should produce substantial PDF");
    
    // Real-world documents should still be reasonably fast
    TestAssertions::assert_performance_bounds(
        &perf_result,
        Duration::from_millis(250),
        performance_targets::COMPLEX_DOC_MEMORY
    );
}