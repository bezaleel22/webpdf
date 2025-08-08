//! # End-to-End Pipeline Tests
//!
//! Comprehensive tests using real-world HTML documents to validate the complete
//! HTML-to-PDF conversion pipeline under realistic conditions.

mod test_utils;

use test_utils::*;
use webpdf::*;
use std::time::Instant;

/// Test with a realistic business document (invoice)
#[test]
fn test_e2e_business_invoice() {
    let html = "<!DOCTYPE html>
<html lang=\"en\">
<head>
    <meta charset=\"UTF-8\">
    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">
    <title>Invoice #12345</title>
    <style>
        * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }
        
        body {
            font-family: Arial, sans-serif;
            line-height: 1.6;
            color: #333;
            max-width: 800px;
            margin: 0 auto;
            padding: 20px;
        }
        
        .header {
            display: flex;
            justify-content: space-between;
            align-items: center;
            border-bottom: 2px solid #007acc;
            padding-bottom: 20px;
            margin-bottom: 30px;
        }
        
        .logo {
            font-size: 24px;
            font-weight: bold;
            color: #007acc;
        }
        
        .invoice-info {
            text-align: right;
        }
        
        .invoice-info h1 {
            color: #007acc;
            margin-bottom: 10px;
        }
        
        .billing-info {
            display: flex;
            justify-content: space-between;
            margin-bottom: 30px;
        }
        
        .billing-section {
            flex: 1;
            margin-right: 20px;
        }
        
        .billing-section h3 {
            background: #f5f5f5;
            padding: 10px;
            margin-bottom: 10px;
            border-left: 4px solid #007acc;
        }
        
        .items-table {
            width: 100%;
            border-collapse: collapse;
            margin-bottom: 30px;
        }
        
        .items-table th,
        .items-table td {
            border: 1px solid #ddd;
            padding: 12px;
            text-align: left;
        }
        
        .items-table th {
            background-color: #007acc;
            color: white;
            font-weight: bold;
        }
        
        .items-table tr:nth-child(even) {
            background-color: #f9f9f9;
        }
        
        .totals {
            text-align: right;
            margin-bottom: 30px;
        }
        
        .totals table {
            margin-left: auto;
            border-collapse: collapse;
        }
        
        .totals td {
            padding: 8px 15px;
            border: 1px solid #ddd;
        }
        
        .totals .total-row {
            background-color: #007acc;
            color: white;
            font-weight: bold;
        }
        
        .footer {
            border-top: 1px solid #ddd;
            padding-top: 20px;
            text-align: center;
            font-size: 14px;
            color: #666;
        }
    </style>
</head>
<body>
    <div class=\"header\">
        <div class=\"logo\">ACME Corp</div>
        <div class=\"invoice-info\">
            <h1>INVOICE</h1>
            <p><strong>Invoice #:</strong> 12345</p>
            <p><strong>Date:</strong> March 15, 2024</p>
            <p><strong>Due Date:</strong> April 15, 2024</p>
        </div>
    </div>
    
    <div class=\"billing-info\">
        <div class=\"billing-section\">
            <h3>Bill To:</h3>
            <p><strong>John Smith</strong></p>
            <p>123 Business Ave</p>
            <p>Suite 456</p>
            <p>City, ST 12345</p>
            <p>United States</p>
        </div>
        
        <div class=\"billing-section\">
            <h3>Ship To:</h3>
            <p><strong>John Smith</strong></p>
            <p>789 Delivery St</p>
            <p>Unit 101</p>
            <p>City, ST 12345</p>
            <p>United States</p>
        </div>
    </div>
    
    <table class=\"items-table\">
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
                <td>Professional Services - Web Development</td>
                <td>40 hours</td>
                <td>$125.00</td>
                <td>$5,000.00</td>
            </tr>
            <tr>
                <td>Domain Registration (.com)</td>
                <td>1 year</td>
                <td>$15.00</td>
                <td>$15.00</td>
            </tr>
            <tr>
                <td>SSL Certificate</td>
                <td>1 year</td>
                <td>$99.00</td>
                <td>$99.00</td>
            </tr>
            <tr>
                <td>Hosting Services</td>
                <td>12 months</td>
                <td>$29.99</td>
                <td>$359.88</td>
            </tr>
        </tbody>
    </table>
    
    <div class=\"totals\">
        <table>
            <tr>
                <td>Subtotal:</td>
                <td>$5,473.88</td>
            </tr>
            <tr>
                <td>Tax (8.5%):</td>
                <td>$465.28</td>
            </tr>
            <tr class=\"total-row\">
                <td>Total:</td>
                <td>$5,939.16</td>
            </tr>
        </table>
    </div>
    
    <div class=\"footer\">
        <p><strong>Payment Terms:</strong> Net 30 days</p>
        <p><strong>Payment Methods:</strong> Check, Wire Transfer, ACH</p>
        <p>Thank you for your business!</p>
        <p>ACME Corp | 555-123-4567 | billing@acmecorp.com</p>
    </div>
</body>
</html>";
    
    let start_time = Instant::now();
    
    // Test with default configuration
    let mut processor = DocumentProcessor::new().unwrap();
    let result = processor.html_to_pdf(html);
    
    let processing_time = start_time.elapsed();
    
    assert!(result.is_ok(), "Business invoice should process successfully");
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
    
    // Verify substantial content
    assert!(pdf_data.len() > 2000, "Invoice PDF should contain substantial content");
    
    // Performance check
    assert!(
        processing_time.as_millis() < 1500,
        "Complex business document should process within 1.5 seconds, took {}ms",
        processing_time.as_millis()
    );
    
    println!("Business invoice E2E test completed in {}ms", processing_time.as_millis());
}

/// Test with a simple HTML document
#[test]
fn test_e2e_simple_document() {
    let html = r#"
        <!DOCTYPE html>
        <html>
        <head>
            <meta charset="UTF-8">
            <title>Simple Test Document</title>
            <style>
                body {
                    font-family: Arial, sans-serif;
                    margin: 40px;
                    line-height: 1.6;
                }
                
                h1 {
                    color: #333;
                    border-bottom: 2px solid #007acc;
                    padding-bottom: 10px;
                }
                
                .content {
                    margin: 20px 0;
                }
                
                .highlight {
                    background: #f0f8ff;
                    padding: 15px;
                    border-left: 4px solid #007acc;
                    margin: 20px 0;
                }
            </style>
        </head>
        <body>
            <h1>Simple Test Document</h1>
            
            <div class="content">
                <p>This is a simple HTML document used for testing the end-to-end pipeline.</p>
                
                <ul>
                    <li>First item</li>
                    <li>Second item with <strong>bold text</strong></li>
                    <li>Third item with <em>italic text</em></li>
                </ul>
                
                <div class="highlight">
                    <p>This is a highlighted section to test CSS styling capabilities.</p>
                </div>
                
                <p>Final paragraph with some additional content to ensure proper layout.</p>
            </div>
        </body>
        </html>
    "#;
    
    let start_time = Instant::now();
    let mut processor = DocumentProcessor::new().unwrap();
    let result = processor.html_to_pdf(html);
    let processing_time = start_time.elapsed();
    
    assert!(result.is_ok(), "Simple document should process successfully");
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
    
    // Simple document should be fast
    assert!(
        processing_time.as_millis() < 500,
        "Simple document should process within 500ms, took {}ms",
        processing_time.as_millis()
    );
    
    println!("Simple document E2E test completed in {}ms", processing_time.as_millis());
}

/// Test with form elements
#[test]
fn test_e2e_form_document() {
    let html = r#"
        <!DOCTYPE html>
        <html>
        <head>
            <meta charset="UTF-8">
            <title>Form Test Document</title>
            <style>
                body {
                    font-family: Arial, sans-serif;
                    max-width: 600px;
                    margin: 0 auto;
                    padding: 20px;
                }
                
                h1 {
                    color: #007acc;
                    text-align: center;
                }
                
                .form-section {
                    background: #f8f9fa;
                    padding: 20px;
                    border-radius: 8px;
                    margin: 20px 0;
                }
                
                .form-group {
                    margin-bottom: 15px;
                }
                
                label {
                    display: block;
                    margin-bottom: 5px;
                    font-weight: bold;
                }
                
                input, textarea, select {
                    width: 100%;
                    padding: 8px;
                    border: 1px solid #ddd;
                    border-radius: 4px;
                    font-size: 14px;
                }
                
                .checkbox-group {
                    display: flex;
                    align-items: center;
                    margin: 10px 0;
                }
                
                .checkbox-group input[type="checkbox"] {
                    width: auto;
                    margin-right: 8px;
                }
            </style>
        </head>
        <body>
            <h1>Contact Information Form</h1>
            
            <div class="form-section">
                <h2>Personal Information</h2>
                
                <div class="form-group">
                    <label for="name">Full Name:</label>
                    <input type="text" id="name" name="name" value="John Doe">
                </div>
                
                <div class="form-group">
                    <label for="email">Email Address:</label>
                    <input type="email" id="email" name="email" value="john@example.com">
                </div>
                
                <div class="form-group">
                    <label for="phone">Phone Number:</label>
                    <input type="tel" id="phone" name="phone" value="(555) 123-4567">
                </div>
                
                <div class="form-group">
                    <label for="country">Country:</label>
                    <select id="country" name="country">
                        <option value="us" selected>United States</option>
                        <option value="ca">Canada</option>
                        <option value="uk">United Kingdom</option>
                        <option value="au">Australia</option>
                    </select>
                </div>
                
                <div class="form-group">
                    <label for="message">Message:</label>
                    <textarea id="message" name="message" rows="4">Please provide additional information about your inquiry.</textarea>
                </div>
                
                <div class="checkbox-group">
                    <input type="checkbox" id="newsletter" name="newsletter" checked>
                    <label for="newsletter">Subscribe to newsletter</label>
                </div>
                
                <div class="checkbox-group">
                    <input type="checkbox" id="terms" name="terms">
                    <label for="terms">I agree to the terms and conditions</label>
                </div>
            </div>
        </body>
        </html>
    "#;
    
    let start_time = Instant::now();
    let mut processor = DocumentProcessor::new().unwrap();
    let result = processor.html_to_pdf(html);
    let processing_time = start_time.elapsed();
    
    assert!(result.is_ok(), "Form document should process successfully");
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
    
    assert!(
        processing_time.as_millis() < 1000,
        "Form document should process within 1 second, took {}ms",
        processing_time.as_millis()
    );
    
    println!("Form document E2E test completed in {}ms", processing_time.as_millis());
}

/// Test error handling in end-to-end scenarios
#[test]
fn test_e2e_error_handling() {
    let mut processor = DocumentProcessor::new().unwrap();
    
    // Test malformed HTML recovery
    let malformed_html = r#"
        <html>
        <head>
            <title>Malformed Test
        <body>
            <h1>Missing closing tags
            <p>Unclosed paragraph
            <div>Nested unclosed
                <span>Multiple levels
        </html>
    "#;
    
    let result = processor.html_to_pdf(malformed_html);
    
    // Should either recover gracefully or fail with informative error
    match result {
        Ok(pdf_data) => {
            TestAssertions::assert_valid_pdf(&pdf_data);
            println!("Malformed HTML recovered successfully");
        }
        Err(error) => {
            assert!(!error.to_string().is_empty(), "Error should have informative message");
            println!("Malformed HTML failed as expected: {}", error);
        }
    }
    
    // Test empty content
    let empty_result = processor.html_to_pdf("");
    match empty_result {
        Ok(pdf_data) => {
            TestAssertions::assert_valid_pdf(&pdf_data);
            println!("Empty content handled successfully");
        }
        Err(error) => {
            println!("Empty content failed as expected: {}", error);
        }
    }
    
    // Test invalid CSS recovery
    let css_error_html = r#"
        <html>
        <head>
            <style>
                .test { color: invalid-color-value; }
                .broken { font-size: not-a-size; margin: broken; }
                invalid-selector-syntax {{{
            </style>
        </head>
        <body>
            <div class="test">Content with CSS errors</div>
        </body>
        </html>
    "#;
    
    let css_result = processor.html_to_pdf(css_error_html);
    match css_result {
        Ok(pdf_data) => {
            TestAssertions::assert_valid_pdf(&pdf_data);
            println!("CSS errors recovered successfully");
        }
        Err(error) => {
            println!("CSS errors failed as expected: {}", error);
        }
    }
}

/// Test performance under concurrent load
#[test]
fn test_e2e_concurrent_processing() {
    use std::sync::Arc;
    use std::thread;
    
    let html = Arc::new(r#"
        <html>
        <head>
            <style>
                body { font-family: Arial; padding: 20px; }
                h1 { color: #007acc; }
                .content { margin: 20px 0; }
            </style>
        </head>
        <body>
            <h1>Concurrent Processing Test</h1>
            <div class="content">
                <p>This document tests concurrent processing capabilities.</p>
                <ul>
                    <li>Item 1</li>
                    <li>Item 2</li>
                    <li>Item 3</li>
                </ul>
            </div>
        </body>
        </html>
    "#.to_string());
    
    let handles: Vec<_> = (0..4).map(|i| {
        let html_clone = Arc::clone(&html);
        thread::spawn(move || {
            let start = Instant::now();
            let mut processor = DocumentProcessor::new().unwrap();
            let result = processor.html_to_pdf(&html_clone);
            let duration = start.elapsed();
            
            match result {
                Ok(pdf_data) => {
                    TestAssertions::assert_valid_pdf(&pdf_data);
                    (i, true, duration, pdf_data.len())
                }
                Err(error) => {
                    println!("Thread {} failed: {}", i, error);
                    (i, false, duration, 0)
                }
            }
        })
    }).collect();
    
    let mut successful_threads = 0;
    let mut total_time = std::time::Duration::default();
    
    for handle in handles {
        let (thread_id, success, duration, size) = handle.join().unwrap();
        if success {
            successful_threads += 1;
            total_time += duration;
            println!("Thread {} completed in {}ms, PDF size: {} bytes", 
                     thread_id, duration.as_millis(), size);
        }
    }
    
    assert!(successful_threads >= 3, "At least 3 out of 4 concurrent threads should succeed");
    
    let avg_time = total_time / successful_threads;
    assert!(
        avg_time.as_millis() < 1000,
        "Average concurrent processing time should be <1s, was {}ms",
        avg_time.as_millis()
    );
    
    println!("Concurrent processing: {}/{} threads successful, avg time: {}ms", 
             successful_threads, 4, avg_time.as_millis());
}

/// Test memory stability under load
#[test]
fn test_e2e_memory_stability() {
    let html = r#"
        <html>
        <head>
            <style>
                body { font-family: Arial; padding: 20px; }
                .section { margin: 20px 0; padding: 15px; background: #f5f5f5; }
                h2 { color: #007acc; }
            </style>
        </head>
        <body>
            <h1>Memory Stability Test</h1>
            <div class="section">
                <h2>Section 1</h2>
                <p>This document tests memory stability over multiple conversions.</p>
            </div>
            <div class="section">
                <h2>Section 2</h2>
                <p>Each conversion should clean up resources properly.</p>
            </div>
        </body>
        </html>
    "#;
    
    // Process many documents to test for memory leaks
    for batch in 0..3 {
        let mut processor = DocumentProcessor::new().unwrap();
        
        for doc in 0..10 {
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
    
    println!("Memory stability test completed successfully");
}

/// Test with different viewport configurations
#[test]
fn test_e2e_viewport_configurations() {
    let html = r#"
        <html>
        <head>
            <style>
                body { font-family: Arial; margin: 20px; }
                .responsive { width: 100%; background: #f0f0f0; padding: 20px; }
                h1 { color: #007acc; }
            </style>
        </head>
        <body>
            <h1>Viewport Test Document</h1>
            <div class="responsive">
                <p>This content should adapt to different viewport sizes.</p>
            </div>
        </body>
        </html>
    "#;
    
    let viewports = vec![
        (595.0, 842.0),  // A4
        (612.0, 792.0),  // Letter
        (1024.0, 768.0), // Landscape
        (320.0, 568.0),  // Mobile
    ];
    
    for (width, height) in viewports {
        let config = create_test_config(width, height, 96.0);
        let mut processor = DocumentProcessor::with_config(config).unwrap();
        let result = processor.html_to_pdf(html);
        
        assert!(
            result.is_ok(),
            "Should work with viewport {}x{}",
            width, height
        );
        
        let pdf_data = result.unwrap();
        TestAssertions::assert_valid_pdf(&pdf_data);
        
        println!("Viewport {}x{} processed successfully", width, height);
    }
}

/// Test with different DPI settings
#[test]
fn test_e2e_dpi_configurations() {
    let html = r#"
        <html>
        <head>
            <style>
                body { font-family: Arial; margin: 20px; }
                .content { padding: 10px; border: 1px solid #ccc; }
                h1 { font-size: 24px; color: #007acc; }
            </style>
        </head>
        <body>
            <h1>DPI Test Document</h1>
            <div class="content">
                <p>This content should render at different DPI settings.</p>
            </div>
        </body>
        </html>
    "#;
    
    let dpi_values = vec![72.0, 96.0, 150.0, 300.0];
    
    for dpi in dpi_values {
        let config = create_test_config(595.0, 842.0, dpi);
        let mut processor = DocumentProcessor::with_config(config).unwrap();
        let result = processor.html_to_pdf(html);
        
        assert!(result.is_ok(), "Should work with DPI {}", dpi);
        
        let pdf_data = result.unwrap();
        TestAssertions::assert_valid_pdf(&pdf_data);
        
        println!("DPI {} processed successfully, size: {} bytes", dpi, pdf_data.len());
    }
}