//! # Module Integration Tests
//!
//! Tests for validating integration between different WebPDF modules.
//! Ensures that Parser, Style, Layout, and Render modules work together seamlessly.

mod test_utils;

use test_utils::*;
use webpdf::*;
use std::time::Instant;

/// Test Parser → Style module integration
#[test]
fn test_parser_style_integration() {
    let html = r#"
        <html>
            <head>
                <style>
                    h1 { color: red; font-size: 24px; }
                    .highlight { background: yellow; }
                </style>
            </head>
            <body>
                <h1 class="highlight">Styled Header</h1>
                <p>Regular paragraph</p>
            </body>
        </html>
    "#;
    
    let mut processor = DocumentProcessor::new().unwrap();
    let result = processor.html_to_pdf(html);
    
    assert!(result.is_ok(), "Parser→Style integration should work");
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
    
    // Verify that styles were applied by checking that PDF generation succeeded
    // with embedded CSS
    assert!(pdf_data.len() > 100, "PDF should contain styled content");
}

/// Test Style → Layout module integration
#[test]
fn test_style_layout_integration() {
    let html = r#"
        <html>
            <body>
                <div style="width: 200px; height: 100px; margin: 10px; padding: 5px;">
                    <p style="font-size: 14px; line-height: 1.5;">
                        This text should be laid out according to the styling constraints.
                    </p>
                </div>
            </body>
        </html>
    "#;
    
    let config = create_test_config(800.0, 600.0, 96.0);
    let mut processor = DocumentProcessor::with_config(config).unwrap();
    let result = processor.html_to_pdf(html);
    
    assert!(result.is_ok(), "Style→Layout integration should work");
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
}

/// Test Layout → Render module integration
#[test]
fn test_layout_render_integration() {
    let html = r#"
        <html>
            <body>
                <div style="position: absolute; top: 50px; left: 100px;">
                    <h2>Positioned Content</h2>
                </div>
                <div style="float: left; width: 300px;">
                    <p>Floating content that should be rendered correctly.</p>
                </div>
                <div style="clear: both;">
                    <p>Content after float clear.</p>
                </div>
            </body>
        </html>
    "#;
    
    let mut processor = DocumentProcessor::new().unwrap();
    let result = processor.html_to_pdf(html);
    
    assert!(result.is_ok(), "Layout→Render integration should work");
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
}

/// Test full Parser → Style → Layout → Render pipeline
#[test]
fn test_full_pipeline_integration() {
    let html = "<!DOCTYPE html>
<html>
    <head>
        <meta charset=\"UTF-8\">
        <title>Full Pipeline Test</title>
        <style>
            body {
                font-family: Arial, sans-serif;
                margin: 40px;
                line-height: 1.6;
            }
            
            .header {
                background: #f0f0f0;
                padding: 20px;
                border: 1px solid #ccc;
                margin-bottom: 20px;
            }
            
            .content {
                display: flex;
                gap: 20px;
            }
            
            .sidebar {
                width: 200px;
                background: #e8e8e8;
                padding: 15px;
            }
            
            .main {
                flex: 1;
                padding: 15px;
            }
            
            .footer {
                margin-top: 30px;
                text-align: center;
                font-size: 12px;
                color: #666;
            }
        </style>
    </head>
    <body>
        <div class=\"header\">
            <h1>Document Title</h1>
            <p>This tests the complete pipeline from HTML parsing to PDF rendering.</p>
        </div>
        
        <div class=\"content\">
            <div class=\"sidebar\">
                <h3>Navigation</h3>
                <ul>
                    <li>Item 1</li>
                    <li>Item 2</li>
                    <li>Item 3</li>
                </ul>
            </div>
            
            <div class=\"main\">
                <h2>Main Content</h2>
                <p>This paragraph contains <strong>bold text</strong> and <em>italic text</em>.</p>
                <p>It also includes <a href=\"#test\">links</a> and various formatting.</p>
                
                <h3>Subsection</h3>
                <ol>
                    <li>First ordered item</li>
                    <li>Second ordered item</li>
                    <li>Third ordered item</li>
                </ol>
            </div>
        </div>
        
        <div class=\"footer\">
            <p>&copy; 2024 WebPDF Integration Test</p>
        </div>
    </body>
</html>";
    
    let start_time = Instant::now();
    let mut processor = DocumentProcessor::new().unwrap();
    let result = processor.html_to_pdf(html);
    let processing_time = start_time.elapsed();
    
    assert!(result.is_ok(), "Full pipeline integration should work");
    let pdf_data = result.unwrap();
    
    // Validate PDF output
    TestAssertions::assert_valid_pdf(&pdf_data);
    assert!(pdf_data.len() > 1000, "Complex document should generate substantial PDF content");
    
    // Validate performance
    assert!(
        processing_time.as_millis() < 1000,
        "Full pipeline should complete within 1 second for complex document, took {}ms",
        processing_time.as_millis()
    );
    
    println!("Full pipeline integration test completed in {}ms", processing_time.as_millis());
}

/// Test module integration with different viewport sizes
#[test]
fn test_integration_viewport_variations() {
    let html = r#"
        <html>
            <body>
                <div style="width: 100%; background: #f0f0f0;">
                    <h1>Responsive Content</h1>
                    <p style="width: 50%;">This content should adapt to different viewport sizes.</p>
                </div>
            </body>
        </html>
    "#;
    
    let viewports = vec![
        (595.0, 842.0),  // A4
        (612.0, 792.0),  // Letter
        (1024.0, 768.0), // Landscape tablet
        (320.0, 568.0),  // Mobile portrait
    ];
    
    for (width, height) in viewports {
        let config = create_test_config(width, height, 96.0);
        let mut processor = DocumentProcessor::with_config(config).unwrap();
        let result = processor.html_to_pdf(html);
        
        assert!(
            result.is_ok(),
            "Integration should work with viewport {}x{}",
            width, height
        );
        
        let pdf_data = result.unwrap();
        TestAssertions::assert_valid_pdf(&pdf_data);
    }
}

/// Test module integration with different DPI settings
#[test]
fn test_integration_dpi_variations() {
    let html = r#"
        <html>
            <body>
                <h1>DPI Test Document</h1>
                <p>This content should render correctly at different DPI settings.</p>
                <div style="width: 100px; height: 50px; background: #ccc;">Fixed size element</div>
            </body>
        </html>
    "#;
    
    let dpi_values = vec![72.0, 96.0, 150.0, 300.0];
    
    for dpi in dpi_values {
        let config = create_test_config(595.0, 842.0, dpi);
        let mut processor = DocumentProcessor::with_config(config).unwrap();
        let result = processor.html_to_pdf(html);
        
        assert!(
            result.is_ok(),
            "Integration should work with DPI {}",
            dpi
        );
        
        let pdf_data = result.unwrap();
        TestAssertions::assert_valid_pdf(&pdf_data);
        
        // Higher DPI should generally produce larger files (more detail)
        assert!(pdf_data.len() > 50, "PDF should contain content at DPI {}", dpi);
    }
}

/// Test module integration with external CSS
#[test]
fn test_integration_external_css() {
    let html = r#"
        <html>
            <head>
                <title>External CSS Test</title>
            </head>
            <body>
                <div class="container">
                    <h1 class="title">External CSS Test</h1>
                    <p class="content">This content is styled with external CSS.</p>
                    <div class="box">Styled box</div>
                </div>
            </body>
        </html>
    "#;
    
    let css = r#"
        .container {
            max-width: 800px;
            margin: 0 auto;
            padding: 20px;
        }
        
        .title {
            color: #333;
            border-bottom: 2px solid #007acc;
            padding-bottom: 10px;
        }
        
        .content {
            font-size: 16px;
            line-height: 1.6;
            margin: 20px 0;
        }
        
        .box {
            width: 200px;
            height: 100px;
            background: linear-gradient(45deg, #ff6b6b, #4ecdc4);
            display: flex;
            align-items: center;
            justify-content: center;
            color: white;
            font-weight: bold;
        }
    "#;
    
    let mut processor = DocumentProcessor::new().unwrap();
    let result = processor.html_css_to_pdf(html, css);
    
    assert!(result.is_ok(), "Integration with external CSS should work");
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
}

/// Test module integration error propagation
#[test]
fn test_integration_error_propagation() {
    let mut processor = DocumentProcessor::new().unwrap();
    
    // Test cases that should trigger errors in different modules
    let error_cases = vec![
        ("parser_error", "<html><body><div<p>Malformed HTML</p></div></body></html>"),
        ("style_error", r#"<html><head><style>invalid { css syntax</style></head><body><p>Test</p></body></html>"#),
        ("empty_content", ""),
    ];
    
    for (case_name, html) in error_cases {
        let result = processor.html_to_pdf(html);
        
        // Should either recover gracefully or propagate error appropriately
        match result {
            Ok(pdf_data) => {
                // Error recovery succeeded
                TestAssertions::assert_valid_pdf(&pdf_data);
                println!("Case '{}' recovered successfully", case_name);
            }
            Err(error) => {
                // Error was propagated - should be informative
                assert!(!error.to_string().is_empty(), "Error for case '{}' should have message", case_name);
                println!("Case '{}' failed as expected: {}", case_name, error);
            }
        }
    }
}

/// Test module integration with complex nested structures
#[test]
fn test_integration_complex_nesting() {
    let html = r#"
        <html>
            <body>
                <div style="border: 1px solid #000; padding: 10px;">
                    <div style="background: #f0f0f0; margin: 5px;">
                        <div style="padding: 10px;">
                            <h3 style="margin: 0 0 10px 0;">Nested Header</h3>
                            <div style="display: flex;">
                                <div style="flex: 1; margin-right: 10px;">
                                    <p>Left column content with <span style="font-weight: bold;">bold text</span>.</p>
                                    <ul style="margin: 10px 0;">
                                        <li>Nested list item 1</li>
                                        <li>Nested list item 2
                                            <ul>
                                                <li>Sub-item A</li>
                                                <li>Sub-item B</li>
                                            </ul>
                                        </li>
                                    </ul>
                                </div>
                                <div style="flex: 1;">
                                    <p>Right column content.</p>
                                    <div style="border: 1px dashed #999; padding: 5px;">
                                        <small>Nested box with smaller text.</small>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </body>
        </html>
    "#;
    
    let start_time = Instant::now();
    let mut processor = DocumentProcessor::new().unwrap();
    let result = processor.html_to_pdf(html);
    let processing_time = start_time.elapsed();
    
    assert!(result.is_ok(), "Complex nested structure integration should work");
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
    
    // Complex nesting should still be reasonably fast
    assert!(
        processing_time.as_millis() < 500,
        "Complex nesting should process within 500ms, took {}ms",
        processing_time.as_millis()
    );
}

/// Test module integration with tables
#[test]
fn test_integration_table_support() {
    let html = "<!DOCTYPE html>
<html>
    <head>
        <style>
            table {
                border-collapse: collapse;
                width: 100%;
                margin: 20px 0;
            }
            
            th, td {
                border: 1px solid #ddd;
                padding: 8px;
                text-align: left;
            }
            
            th {
                background-color: #f2f2f2;
                font-weight: bold;
            }
            
            tr:nth-child(even) {
                background-color: #f9f9f9;
            }
        </style>
    </head>
    <body>
        <h2>Table Integration Test</h2>
        <table>
            <thead>
                <tr>
                    <th>Column 1</th>
                    <th>Column 2</th>
                    <th>Column 3</th>
                </tr>
            </thead>
            <tbody>
                <tr>
                    <td>Row 1, Cell 1</td>
                    <td>Row 1, Cell 2</td>
                    <td>Row 1, Cell 3</td>
                </tr>
                <tr>
                    <td>Row 2, Cell 1</td>
                    <td colspan=\"2\">Row 2, Merged Cells</td>
                </tr>
                <tr>
                    <td rowspan=\"2\">Merged Rows</td>
                    <td>Row 3, Cell 2</td>
                    <td>Row 3, Cell 3</td>
                </tr>
                <tr>
                    <td>Row 4, Cell 2</td>
                    <td>Row 4, Cell 3</td>
                </tr>
            </tbody>
        </table>
    </body>
</html>";
    
    let mut processor = DocumentProcessor::new().unwrap();
    let result = processor.html_to_pdf(html);
    
    assert!(result.is_ok(), "Table integration should work");
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
}

/// Test module integration performance under load
#[test]
fn test_integration_performance_load() {
    let html = r#"
        <html>
            <body>
                <h1>Load Test Document</h1>
                <p>This document tests module integration under load.</p>
            </body>
        </html>
    "#;
    
    let mut processor = DocumentProcessor::new().unwrap();
    let start_time = Instant::now();
    
    // Process multiple documents quickly
    for i in 0..10 {
        let dynamic_html = format!(
            r#"<html><body><h1>Document {}</h1><p>Content for document number {}.</p></body></html>"#,
            i, i
        );
        
        let result = processor.html_to_pdf(&dynamic_html);
        assert!(result.is_ok(), "Load test iteration {} should succeed", i);
        
        let pdf_data = result.unwrap();
        TestAssertions::assert_valid_pdf(&pdf_data);
    }
    
    let total_time = start_time.elapsed();
    let avg_time = total_time.as_millis() / 10;
    
    assert!(
        avg_time < 100,
        "Average processing time under load should be <100ms, was {}ms",
        avg_time
    );
    
    println!("Load test: 10 documents processed in {}ms (avg: {}ms)", 
             total_time.as_millis(), avg_time);
}

/// Test module integration memory stability
#[test]
fn test_integration_memory_stability() {
    let html = r#"
        <html>
            <body>
                <h1>Memory Stability Test</h1>
                <div style="width: 500px;">
                    <p>This test ensures that module integration doesn't leak memory over multiple operations.</p>
                </div>
            </body>
        </html>
    "#;
    
    // Process many documents to test for memory leaks
    for batch in 0..5 {
        let mut processor = DocumentProcessor::new().unwrap();
        
        for doc in 0..20 {
            let dynamic_html = format!(
                r#"<html><body><h1>Batch {} Document {}</h1><p>Memory test content.</p></body></html>"#,
                batch, doc
            );
            
            let result = processor.html_to_pdf(&dynamic_html);
            assert!(result.is_ok(), "Memory stability test batch {} doc {} should succeed", batch, doc);
            
            let pdf_data = result.unwrap();
            TestAssertions::assert_valid_pdf(&pdf_data);
        }
        
        // Processor goes out of scope, should clean up memory
    }
    
    // Final test to ensure system is still stable
    let mut final_processor = DocumentProcessor::new().unwrap();
    let result = final_processor.html_to_pdf(html);
    assert!(result.is_ok(), "Final memory stability test should succeed");
}