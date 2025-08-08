//! # Test Utilities and Helpers
//!
//! Common testing patterns, utilities, and helper functions for the WebPDF test suite.

use webpdf::document::{DocumentProcessor, DocumentBuilder};
use webpdf::utils::{WebPdfResult, Config};
use webpdf::document::pipeline::PipelineMetrics;
use std::time::{Duration, Instant};

/// Test data container for HTML/CSS test cases
#[derive(Debug, Clone)]
pub struct TestDocument {
    pub name: String,
    pub html: String,
    pub css: Option<String>,
    pub expected_elements: usize,
    pub expected_pages: usize,
    pub description: String,
}

/// Performance measurement result
#[derive(Debug, Clone)]
pub struct PerformanceResult {
    pub test_name: String,
    pub duration: Duration,
    pub memory_usage: usize,
    pub success: bool,
    pub document_size: usize,
    pub pdf_size: usize,
}

/// Test assertion helpers
pub struct TestAssertions;

/// Document processor for testing
pub struct TestProcessor {
    processor: DocumentProcessor,
    performance_results: Vec<PerformanceResult>,
}

/// Standard test documents for consistent testing
pub struct TestDocuments;

impl TestDocuments {
    /// Simple HTML document for basic testing
    pub fn simple() -> TestDocument {
        TestDocument {
            name: "simple".to_string(),
            html: "<html><head><title>Simple Test</title></head><body><h1>Hello World</h1><p>This is a simple test document.</p></body></html>".to_string(),
            css: Some("h1 { color: blue; } p { font-size: 14px; }".to_string()),
            expected_elements: 4,
            expected_pages: 1,
            description: "Basic HTML document with minimal CSS".to_string(),
        }
    }

    /// Complex document with multiple styling features
    pub fn complex() -> TestDocument {
        TestDocument {
            name: "complex".to_string(),
            html: "<html><head><title>Complex Test</title></head><body><header><h1 id=\"title\">Complex Document</h1></header><main><section id=\"section1\"><h2>First Section</h2><p>Paragraph with <strong>bold</strong> text.</p></section></main></body></html>".to_string(),
            css: Some("body { font-family: Arial; } #title { color: blue; } section { margin: 20px; }".to_string()),
            expected_elements: 10,
            expected_pages: 1,
            description: "Complex document with CSS classes and IDs".to_string(),
        }
    }

    /// Multi-page document for pagination testing
    pub fn multi_page() -> TestDocument {
        let mut html = "<html><head><title>Multi-Page Test</title></head><body><h1>Multi-Page Document</h1>".to_string();
        for i in 1..=5 {
            html.push_str(&format!("<section><h2>Section {}</h2><p>Content for section {}</p></section>", i, i));
        }
        html.push_str("</body></html>");
        
        TestDocument {
            name: "multi_page".to_string(),
            html,
            css: Some("section { page-break-inside: avoid; margin: 50px 0; }".to_string()),
            expected_elements: 20,
            expected_pages: 2,
            description: "Large document designed to test multi-page rendering".to_string(),
        }
    }

    /// Error-prone document for error handling testing
    pub fn malformed() -> TestDocument {
        TestDocument {
            name: "malformed".to_string(),
            html: "<html><head><title>Malformed Test</head><body><h1>Test</h1><p>Unclosed paragraph<div>Nested content</div></body>".to_string(),
            css: Some("body { font-family: Arial; } .invalid { color: ; }".to_string()),
            expected_elements: 5,
            expected_pages: 1,
            description: "Document with HTML and CSS errors to test error handling".to_string(),
        }
    }

    /// All standard test documents
    pub fn all() -> Vec<TestDocument> {
        vec![
            Self::simple(),
            Self::complex(),
            Self::multi_page(),
            Self::malformed(),
        ]
    }
}

impl TestProcessor {
    /// Create a new test processor
    pub fn new() -> WebPdfResult<Self> {
        let processor = DocumentProcessor::new()?;
        Ok(Self {
            processor,
            performance_results: Vec::new(),
        })
    }

    /// Create test processor with custom config
    pub fn with_config(config: Config) -> WebPdfResult<Self> {
        let processor = DocumentProcessor::with_config(config)?;
        Ok(Self {
            processor,
            performance_results: Vec::new(),
        })
    }

    /// Process document with performance measurement
    pub fn process_with_measurement(&mut self, test_doc: &TestDocument) -> WebPdfResult<PerformanceResult> {
        let start_time = Instant::now();
        let start_memory = self.get_memory_usage();
        
        let result = self.processor.html_to_pdf(&test_doc.html);
        
        let duration = start_time.elapsed();
        let end_memory = self.get_memory_usage();
        let memory_usage = end_memory.saturating_sub(start_memory);
        
        let pdf_size = result.as_ref().map(|data| data.len()).unwrap_or(0);
        let success = result.is_ok();
        
        let perf_result = PerformanceResult {
            test_name: test_doc.name.clone(),
            duration,
            memory_usage,
            success,
            document_size: test_doc.html.len() + test_doc.css.as_ref().map(|c| c.len()).unwrap_or(0),
            pdf_size,
        };
        
        self.performance_results.push(perf_result.clone());
        
        match result {
            Ok(_) => Ok(perf_result),
            Err(e) => Err(e),
        }
    }

    /// Get current memory usage (simplified)
    fn get_memory_usage(&self) -> usize {
        0 // Placeholder for actual memory measurement
    }

    /// Get performance results
    pub fn performance_results(&self) -> &[PerformanceResult] {
        &self.performance_results
    }

    /// Clear performance results
    pub fn clear_results(&mut self) {
        self.performance_results.clear();
    }

    /// Get processor metrics
    pub fn metrics(&self) -> &PipelineMetrics {
        self.processor.metrics()
    }
}

impl TestAssertions {
    /// Assert that performance is within acceptable bounds
    pub fn assert_performance_bounds(result: &PerformanceResult, max_duration: Duration, max_memory: usize) {
        assert!(
            result.duration <= max_duration,
            "Performance test '{}' took {}ms, expected <= {}ms",
            result.test_name,
            result.duration.as_millis(),
            max_duration.as_millis()
        );
        
        assert!(
            result.memory_usage <= max_memory,
            "Performance test '{}' used {} bytes, expected <= {} bytes",
            result.test_name,
            result.memory_usage,
            max_memory
        );
    }

    /// Assert that PDF output is valid (basic checks)
    pub fn assert_valid_pdf(pdf_data: &[u8]) {
        assert!(!pdf_data.is_empty(), "PDF data should not be empty");
        assert!(pdf_data.len() > 100, "PDF should be at least 100 bytes");
        
        // Check PDF header
        assert!(
            pdf_data.starts_with(b"%PDF"),
            "PDF should start with %PDF header"
        );
    }

    /// Assert pipeline metrics are reasonable
    pub fn assert_pipeline_metrics(metrics: &PipelineMetrics) {
        assert!(
            metrics.total_documents > 0,
            "Should have processed at least one document"
        );
        
        assert!(
            metrics.error_rate <= 0.1,
            "Error rate should be <= 10%, got {:.2}%",
            metrics.error_rate * 100.0
        );
    }
}

/// Create a test configuration with specified parameters
pub fn create_test_config(viewport_width: f32, viewport_height: f32, dpi: f32) -> Config {
    Config::builder()
        .viewport(viewport_width, viewport_height)
        .dpi(dpi)
        .default_font("Arial")
        .font_size(12.0)
        .build()
        .expect("Test config should be valid")
}

/// Performance target constants for testing
pub mod performance_targets {
    use std::time::Duration;
    
    pub const PARSING_TARGET: Duration = Duration::from_millis(10);
    pub const STYLING_TARGET: Duration = Duration::from_millis(5);
    pub const LAYOUT_TARGET: Duration = Duration::from_millis(20);
    pub const RENDERING_TARGET: Duration = Duration::from_millis(50);
    pub const END_TO_END_TARGET: Duration = Duration::from_millis(100);
    
    pub const MEMORY_TARGET: usize = 50 * 1024 * 1024; // 50MB
    pub const SIMPLE_DOC_MEMORY: usize = 5 * 1024 * 1024; // 5MB
    pub const COMPLEX_DOC_MEMORY: usize = 20 * 1024 * 1024; // 20MB
}

/// Utility function to compare floating point values in tests
pub fn assert_float_eq(a: f32, b: f32, epsilon: f32) {
    assert!(
        (a - b).abs() < epsilon,
        "Float values not equal: {} vs {} (epsilon: {})",
        a, b, epsilon
    );
}

/// Create a minimal test document for quick testing
pub fn minimal_test_document() -> TestDocument {
    TestDocument {
        name: "minimal".to_string(),
        html: "<html><body><h1>Test</h1></body></html>".to_string(),
        css: None,
        expected_elements: 3,
        expected_pages: 1,
        description: "Minimal test document".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_creation() {
        let simple = TestDocuments::simple();
        assert_eq!(simple.name, "simple");
        assert!(!simple.html.is_empty());
        assert!(simple.css.is_some());
        assert_eq!(simple.expected_pages, 1);
    }

    #[test]
    fn test_all_documents() {
        let docs = TestDocuments::all();
        assert_eq!(docs.len(), 4);
        
        let names: Vec<_> = docs.iter().map(|d| &d.name).collect();
        assert!(names.contains(&&"simple".to_string()));
        assert!(names.contains(&&"complex".to_string()));
        assert!(names.contains(&&"multi_page".to_string()));
        assert!(names.contains(&&"malformed".to_string()));
    }

    #[test]
    fn test_performance_result() {
        let result = PerformanceResult {
            test_name: "test".to_string(),
            duration: Duration::from_millis(50),
            memory_usage: 1024,
            success: true,
            document_size: 500,
            pdf_size: 2048,
        };
        
        assert_eq!(result.test_name, "test");
        assert!(result.success);
        assert!(result.duration.as_millis() < 100);
    }

    #[test]
    fn test_float_comparison() {
        assert_float_eq(1.0, 1.0001, 0.001);
    }
}