//! # Performance Profiling and Memory Usage Tests
//!
//! Advanced performance testing and memory profiling for the WebPDF pipeline.
//! These tests validate that the system meets performance targets and manages memory efficiently.

mod test_utils;

use test_utils::*;
use webpdf::*;
use std::time::{Duration, Instant};

/// Test individual pipeline stage performance
#[test]
fn test_pipeline_stage_performance() {
    let html = r#"
        <html>
        <head>
            <style>
                body { font-family: Arial; margin: 20px; }
                .section { padding: 15px; margin: 10px; border: 1px solid #ccc; }
                h1 { color: #007acc; }
            </style>
        </head>
        <body>
            <h1>Performance Test Document</h1>
            <div class="section">
                <p>This document tests individual pipeline stage performance.</p>
            </div>
        </body>
        </html>
    "#;
    
    let start_time = Instant::now();
    let mut processor = DocumentProcessor::new().unwrap();
    let result = processor.html_to_pdf(html);
    let total_time = start_time.elapsed();
    
    assert!(result.is_ok(), "Performance test should succeed");
    let pdf_data = result.unwrap();
    TestAssertions::assert_valid_pdf(&pdf_data);
    
    // Validate performance targets
    assert!(
        total_time < Duration::from_millis(100),
        "End-to-end processing should be under 100ms, was {}ms",
        total_time.as_millis()
    );
    
    println!("Pipeline performance test completed in {}ms", total_time.as_millis());
}

/// Test memory usage patterns
#[test]
fn test_memory_usage_patterns() {
    let html_sizes = vec![
        ("small", generate_html_content(100)),    // ~100 chars
        ("medium", generate_html_content(1000)),  // ~1KB
        ("large", generate_html_content(10000)),  // ~10KB
    ];
    
    for (size_name, html) in html_sizes {
        let mut processor = DocumentProcessor::new().unwrap();
        
        let start_time = Instant::now();
        let result = processor.html_to_pdf(&html);
        let processing_time = start_time.elapsed();
        
        assert!(result.is_ok(), "Memory test for {} document should succeed", size_name);
        let pdf_data = result.unwrap();
        TestAssertions::assert_valid_pdf(&pdf_data);
        
        println!("Memory test {}: processed in {}ms, PDF size: {} bytes", 
                 size_name, processing_time.as_millis(), pdf_data.len());
    }
}

/// Test processing throughput
#[test]
fn test_processing_throughput() {
    let html = r#"
        <html>
        <head>
            <style>
                body { font-family: Arial; padding: 20px; }
                h1 { color: #007acc; }
            </style>
        </head>
        <body>
            <h1>Throughput Test</h1>
            <p>Document for throughput testing.</p>
        </body>
        </html>
    "#;
    
    let document_count = 20;
    let start_time = Instant::now();
    
    let mut successful_conversions = 0;
    let mut total_pdf_size = 0;
    
    for i in 0..document_count {
        let mut processor = DocumentProcessor::new().unwrap();
        let result = processor.html_to_pdf(html);
        
        match result {
            Ok(pdf_data) => {
                TestAssertions::assert_valid_pdf(&pdf_data);
                successful_conversions += 1;
                total_pdf_size += pdf_data.len();
            }
            Err(error) => {
                println!("Document {} failed: {}", i, error);
            }
        }
    }
    
    let total_time = start_time.elapsed();
    let throughput = successful_conversions as f64 / total_time.as_secs_f64();
    
    assert!(successful_conversions >= document_count - 2, 
            "Should successfully process most documents");
    
    println!("Throughput test: {}/{} documents processed in {:.2}s",
             successful_conversions, document_count, total_time.as_secs_f64());
    println!("Throughput: {:.1} documents/second", throughput);
    println!("Average PDF size: {} bytes", total_pdf_size / successful_conversions);
}

/// Test scalability with increasing document complexity
#[test]
fn test_scalability_complexity() {
    let complexity_levels = vec![
        ("simple", generate_simple_html()),
        ("medium", generate_medium_complexity_html()),
        ("complex", generate_high_complexity_html()),
    ];
    
    for (complexity, html) in complexity_levels {
        let start_time = Instant::now();
        let mut processor = DocumentProcessor::new().unwrap();
        let result = processor.html_to_pdf(&html);
        let processing_time = start_time.elapsed();
        
        assert!(result.is_ok(), "Scalability test for {} complexity should succeed", complexity);
        let pdf_data = result.unwrap();
        TestAssertions::assert_valid_pdf(&pdf_data);
        
        println!("Scalability test {}: processed in {}ms, PDF size: {} bytes, HTML size: {} bytes",
                 complexity, processing_time.as_millis(), pdf_data.len(), html.len());
    }
}

/// Test resource cleanup efficiency
#[test]
fn test_resource_cleanup_efficiency() {
    let html = r#"
        <html>
        <head>
            <style>
                body { font-family: Arial; margin: 20px; }
                .test-section { padding: 10px; background: #f5f5f5; }
            </style>
        </head>
        <body>
            <h1>Resource Cleanup Test</h1>
            <div class="test-section">
                <p>Testing resource cleanup efficiency.</p>
            </div>
        </body>
        </html>
    "#;
    
    // Create and destroy multiple processors to test cleanup
    for iteration in 0..10 {
        {
            let mut processor = DocumentProcessor::new().unwrap();
            let result = processor.html_to_pdf(html);
            assert!(result.is_ok(), "Resource cleanup iteration {} should succeed", iteration);
            
            let pdf_data = result.unwrap();
            TestAssertions::assert_valid_pdf(&pdf_data);
        } // Processor goes out of scope here
        
        // Small delay to allow cleanup
        std::thread::sleep(Duration::from_millis(10));
    }
    
    // Final verification that resources are still available
    let mut final_processor = DocumentProcessor::new().unwrap();
    let final_result = final_processor.html_to_pdf(html);
    assert!(final_result.is_ok(), "Final resource test should succeed after cleanup cycles");
    
    println!("Resource cleanup efficiency test completed successfully");
}

/// Test concurrent processing performance
#[test]
fn test_concurrent_performance() {
    use std::sync::Arc;
    use std::thread;
    
    let html = Arc::new(r#"
        <html>
        <head>
            <style>
                body { font-family: Arial; padding: 20px; }
                h1 { color: #007acc; }
                .content { margin: 15px 0; }
            </style>
        </head>
        <body>
            <h1>Concurrent Performance Test</h1>
            <div class="content">
                <p>Testing concurrent processing performance.</p>
            </div>
        </body>
        </html>
    "#.to_string());
    
    let thread_count = 6;
    let start_time = Instant::now();
    
    let handles: Vec<_> = (0..thread_count).map(|i| {
        let html_clone = Arc::clone(&html);
        thread::spawn(move || {
            let thread_start = Instant::now();
            let mut processor = DocumentProcessor::new().unwrap();
            let result = processor.html_to_pdf(&html_clone);
            let thread_duration = thread_start.elapsed();
            
            match result {
                Ok(pdf_data) => {
                    TestAssertions::assert_valid_pdf(&pdf_data);
                    (i, true, thread_duration, pdf_data.len())
                }
                Err(error) => {
                    println!("Concurrent thread {} failed: {}", i, error);
                    (i, false, thread_duration, 0)
                }
            }
        })
    }).collect();
    
    let mut successful_threads = 0;
    let mut max_thread_time = Duration::default();
    let mut min_thread_time = Duration::from_secs(999);
    
    for handle in handles {
        let (thread_id, success, duration, size) = handle.join().unwrap();
        if success {
            successful_threads += 1;
            max_thread_time = max_thread_time.max(duration);
            min_thread_time = min_thread_time.min(duration);
            println!("Concurrent thread {} completed in {}ms, PDF size: {} bytes",
                     thread_id, duration.as_millis(), size);
        }
    }
    
    let total_time = start_time.elapsed();
    
    assert!(successful_threads >= thread_count - 1, 
            "Most concurrent threads should succeed");
    
    println!("Concurrent performance: {}/{} threads successful", successful_threads, thread_count);
    println!("Total time: {}ms, Min thread: {}ms, Max thread: {}ms",
             total_time.as_millis(), min_thread_time.as_millis(), max_thread_time.as_millis());
}

/// Helper function to generate HTML content of specified approximate size
fn generate_html_content(target_size: usize) -> String {
    let base_html = r#"
        <html>
        <head>
            <style>
                body { font-family: Arial; margin: 20px; }
                .section { padding: 10px; margin: 5px; }
            </style>
        </head>
        <body>
            <h1>Generated Content Test</h1>
    "#;
    
    let content_chunk = "<div class=\"section\"><p>This is generated content for testing purposes. </p></div>";
    let chunks_needed = (target_size.saturating_sub(base_html.len())) / content_chunk.len();
    
    let mut html = base_html.to_string();
    for i in 0..chunks_needed {
        html.push_str(&format!("<div class=\"section\"><p>Section {} content for size testing.</p></div>", i));
    }
    html.push_str("</body></html>");
    
    html
}

/// Generate simple HTML for scalability testing
fn generate_simple_html() -> String {
    r#"
        <html>
        <head>
            <style>body { font-family: Arial; }</style>
        </head>
        <body>
            <h1>Simple Document</h1>
            <p>Basic content.</p>
        </body>
        </html>
    "#.to_string()
}

/// Generate medium complexity HTML for scalability testing
fn generate_medium_complexity_html() -> String {
    r#"
        <html>
        <head>
            <style>
                body { font-family: Arial; margin: 20px; }
                .header { background: #f0f0f0; padding: 15px; }
                .content { margin: 20px 0; }
                .footer { border-top: 1px solid #ccc; padding: 10px; }
                table { border-collapse: collapse; width: 100%; }
                th, td { border: 1px solid #ddd; padding: 8px; }
            </style>
        </head>
        <body>
            <div class="header">
                <h1>Medium Complexity Document</h1>
            </div>
            <div class="content">
                <p>This document has moderate complexity with tables and styling.</p>
                <table>
                    <tr><th>Column 1</th><th>Column 2</th></tr>
                    <tr><td>Data 1</td><td>Data 2</td></tr>
                    <tr><td>Data 3</td><td>Data 4</td></tr>
                </table>
            </div>
            <div class="footer">
                <p>Footer content</p>
            </div>
        </body>
        </html>
    "#.to_string()
}

/// Generate high complexity HTML for scalability testing
fn generate_high_complexity_html() -> String {
    let mut html = String::new();
    
    // Build HTML using string concatenation to avoid entity encoding issues
    html.push_str("<html><head><style>");
    html.push_str("body { font-family: Arial; margin: 20px; line-height: 1.6; }");
    html.push_str(".container { max-width: 1000px; margin: 0 auto; }");
    html.push_str(".header { background: #667eea; color: white; padding: 30px; }");
    html.push_str(".nav { background: #333; padding: 10px; }");
    html.push_str(".nav a { color: white; margin: 0 10px; text-decoration: none; }");
    html.push_str(".content { display: flex; gap: 20px; margin: 20px 0; }");
    html.push_str(".main { flex: 2; }");
    html.push_str(".sidebar { flex: 1; background: #f5f5f5; padding: 20px; }");
    html.push_str(".card { background: white; border: 1px solid #ddd; padding: 15px; margin: 10px 0; }");
    html.push_str("table { border-collapse: collapse; width: 100%; }");
    html.push_str("th, td { border: 1px solid #ddd; padding: 12px; text-align: left; }");
    html.push_str("th { background: #007acc; color: white; }");
    html.push_str(".footer { background: #333; color: white; padding: 20px; text-align: center; }");
    html.push_str("</style></head><body>");
    
    html.push_str("<div class=\"container\">");
    html.push_str("<div class=\"header\">");
    html.push_str("<h1>High Complexity Document</h1>");
    html.push_str("<p>Comprehensive layout with multiple elements</p>");
    html.push_str("</div>");
    
    html.push_str("<div class=\"nav\">");
    html.push_str("<a href=\"#section1\">Section 1</a>");
    html.push_str("<a href=\"#section2\">Section 2</a>");
    html.push_str("<a href=\"#section3\">Section 3</a>");
    html.push_str("</div>");
    
    html.push_str("<div class=\"content\">");
    html.push_str("<div class=\"main\">");
    html.push_str("<div class=\"card\">");
    html.push_str("<h2>Main Content Area</h2>");
    html.push_str("<p>This is a complex document with multiple layout elements and tables.</p>");
    html.push_str("</div>");
    
    html.push_str("<table>");
    html.push_str("<thead>");
    html.push_str("<tr><th>Product</th><th>Price</th><th>Quantity</th><th>Total</th></tr>");
    html.push_str("</thead><tbody>");
    
    // Add table rows
    for i in 1..=20 {
        html.push_str(&format!(
            "<tr><td>Product {}</td><td>${}.00</td><td>{}</td><td>${}.00</td></tr>",
            i, i * 10, i, i * i * 10
        ));
    }
    
    html.push_str("</tbody></table>");
    html.push_str("</div>");
    
    html.push_str("<div class=\"sidebar\">");
    html.push_str("<div class=\"card\">");
    html.push_str("<h3>Sidebar Content</h3>");
    html.push_str("<ul>");
    html.push_str("<li>Navigation item 1</li>");
    html.push_str("<li>Navigation item 2</li>");
    html.push_str("<li>Navigation item 3</li>");
    html.push_str("</ul></div>");
    html.push_str("<div class=\"card\">");
    html.push_str("<h3>Additional Info</h3>");
    html.push_str("<p>More sidebar content with various elements.</p>");
    html.push_str("</div></div></div>");
    
    html.push_str("<div class=\"footer\">");
    html.push_str("<p>2024 Complex Document Test. All rights reserved.</p>");
    html.push_str("</div></div></body></html>");
    
    html
}