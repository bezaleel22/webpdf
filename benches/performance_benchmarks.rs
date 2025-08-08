//! # Performance Benchmarks for WebPDF
//!
//! Comprehensive performance benchmarking suite that measures:
//! - End-to-end pipeline performance
//! - Memory usage and allocation patterns
//! - Scalability with document complexity

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use webpdf::*;
use std::time::Duration;

// Test documents for benchmarking
struct BenchmarkDocuments;

impl BenchmarkDocuments {
    fn simple_html() -> &'static str {
        "<html><head><title>Simple</title></head><body><h1>Hello World</h1><p>Simple test document for benchmarking.</p></body></html>"
    }

    fn simple_css() -> &'static str {
        "h1 { color: blue; font-size: 24px; } p { font-size: 14px; margin: 10px; }"
    }

    fn complex_html() -> String {
        let mut html = String::from("<html><head><title>Complex Document</title></head><body>");
        
        // Add header
        html.push_str("<header><h1>Complex Document</h1><nav>");
        for i in 1..=5 {
            html.push_str(&format!("<a href=\"#section{}\">Section {}</a>", i, i));
        }
        html.push_str("</nav></header>");
        
        // Add main content with multiple sections
        html.push_str("<main>");
        for i in 1..=10 {
            html.push_str(&format!(
                "<section id=\"section{}\"><h2>Section {}</h2><p>This is section {} with substantial content.</p>",
                i, i, i
            ));
            
            // Add lists
            html.push_str("<ul>");
            for j in 1..=5 {
                html.push_str(&format!("<li>List item {} in section {}</li>", j, i));
            }
            html.push_str("</ul>");
            
            // Add tables
            html.push_str("<table><tr><th>Header 1</th><th>Header 2</th></tr>");
            for k in 1..=3 {
                html.push_str(&format!("<tr><td>Data {}</td><td>Value {}</td></tr>", k, k));
            }
            html.push_str("</table></section>");
        }
        html.push_str("</main>");
        
        // Add footer
        html.push_str("<footer><p>Footer content</p></footer></body></html>");
        html
    }

    fn complex_css() -> &'static str {
        r#"
        body { font-family: Arial, sans-serif; margin: 0; padding: 20px; line-height: 1.6; }
        header { background: #333; color: white; padding: 20px; margin-bottom: 30px; }
        nav a { color: white; margin-right: 15px; text-decoration: none; }
        h1 { font-size: 2.5em; margin: 0; }
        h2 { color: #007acc; border-bottom: 2px solid #007acc; padding-bottom: 10px; }
        section { margin-bottom: 30px; padding: 20px; border: 1px solid #ddd; }
        ul { list-style-type: disc; margin: 15px 0; padding-left: 30px; }
        table { width: 100%; border-collapse: collapse; margin: 20px 0; }
        th, td { padding: 10px; text-align: left; border-bottom: 1px solid #ddd; }
        th { background-color: #f8f9fa; font-weight: bold; }
        footer { border-top: 1px solid #ccc; padding-top: 20px; margin-top: 40px; text-align: center; }
        "#
    }

    fn large_document() -> String {
        let mut html = String::from("<html><head><title>Large Document</title></head><body>");
        
        // Generate a large document with many elements
        for section in 1..=50 {
            html.push_str(&format!("<section><h2>Section {}</h2>", section));
            
            for para in 1..=10 {
                html.push_str(&format!(
                    "<p>This is paragraph {} in section {}. Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.</p>",
                    para, section
                ));
            }
            
            html.push_str("</section>");
        }
        
        html.push_str("</body></html>");
        html
    }
}

/// Benchmark end-to-end HTML to PDF conversion with different document sizes
fn bench_end_to_end_conversion(c: &mut Criterion) {
    let mut group = c.benchmark_group("end_to_end_conversion");
    
    // Simple document
    let simple_html = BenchmarkDocuments::simple_html();
    let simple_css = BenchmarkDocuments::simple_css();
    
    group.bench_function("simple_document", |b| {
        b.iter(|| {
            let mut processor = DocumentProcessor::new().unwrap();
            black_box(processor.html_css_to_pdf(
                black_box(simple_html),
                black_box(simple_css)
            )).unwrap()
        })
    });
    
    // Complex document
    let complex_html = BenchmarkDocuments::complex_html();
    let complex_css = BenchmarkDocuments::complex_css();
    
    group.bench_function("complex_document", |b| {
        b.iter(|| {
            let mut processor = DocumentProcessor::new().unwrap();
            black_box(processor.html_css_to_pdf(
                black_box(&complex_html),
                black_box(complex_css)
            )).unwrap()
        })
    });
    
    // Large document
    let large_html = BenchmarkDocuments::large_document();
    
    group.bench_function("large_document", |b| {
        b.iter(|| {
            let mut processor = DocumentProcessor::new().unwrap();
            black_box(processor.html_to_pdf(black_box(&large_html))).unwrap()
        })
    });
    
    group.finish();
}

/// Benchmark different DPI settings
fn bench_dpi_performance(c: &mut Criterion) {
    let mut group = c.benchmark_group("dpi_performance");
    
    let dpi_values = vec![72.0, 96.0, 150.0, 300.0];
    let html = BenchmarkDocuments::simple_html();
    
    for dpi in dpi_values {
        group.bench_with_input(BenchmarkId::new("dpi_conversion", dpi as u32), &dpi, |b, dpi| {
            b.iter(|| {
                let config = Config::builder()
                    .viewport(800.0, 600.0)
                    .dpi(*dpi)
                    .build()
                    .unwrap();
                
                let mut processor = DocumentProcessor::with_config(config).unwrap();
                black_box(processor.html_to_pdf(black_box(html))).unwrap()
            })
        });
    }
    
    group.finish();
}

/// Benchmark different viewport sizes
fn bench_viewport_performance(c: &mut Criterion) {
    let mut group = c.benchmark_group("viewport_performance");
    
    let viewports = vec![
        ("mobile", 375.0, 667.0),
        ("tablet", 768.0, 1024.0),
        ("desktop", 1920.0, 1080.0),
    ];
    
    let html = BenchmarkDocuments::simple_html();
    
    for (name, width, height) in viewports {
        group.bench_with_input(BenchmarkId::new("viewport", name), &(width, height), |b, (w, h)| {
            b.iter(|| {
                let config = Config::builder()
                    .viewport(*w, *h)
                    .dpi(96.0)
                    .build()
                    .unwrap();
                
                let mut processor = DocumentProcessor::with_config(config).unwrap();
                black_box(processor.html_to_pdf(black_box(html))).unwrap()
            })
        });
    }
    
    group.finish();
}

/// Benchmark memory allocation patterns
fn bench_memory_patterns(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_patterns");
    
    // Benchmark repeated processing to check for memory leaks
    let html = BenchmarkDocuments::simple_html();
    
    group.bench_function("repeated_processing", |b| {
        let mut processor = DocumentProcessor::new().unwrap();
        b.iter(|| {
            for _ in 0..10 {
                black_box(processor.html_to_pdf(black_box(html))).unwrap();
            }
        })
    });
    
    // Benchmark batch processing
    let simple_html = BenchmarkDocuments::simple_html().to_string();
    let complex_html = BenchmarkDocuments::complex_html();
    let documents = vec![simple_html, complex_html];
    
    group.bench_function("batch_processing", |b| {
        b.iter(|| {
            let mut processor = DocumentProcessor::new().unwrap();
            for doc in &documents {
                black_box(processor.html_to_pdf(black_box(doc))).unwrap();
            }
        })
    });
    
    group.finish();
}

/// Benchmark scalability with document complexity
fn bench_scalability(c: &mut Criterion) {
    let mut group = c.benchmark_group("scalability");
    
    // Generate documents of varying complexity
    let complexity_levels = vec![1, 5, 10, 25, 50];
    
    for level in complexity_levels {
        let mut html = String::from("<html><head><title>Scalability Test</title></head><body>");
        
        for i in 0..level {
            html.push_str(&format!(
                "<section><h2>Section {}</h2><p>Content for section {}.</p><ul>",
                i + 1, i + 1
            ));
            
            for j in 0..5 {
                html.push_str(&format!("<li>Item {} in section {}</li>", j + 1, i + 1));
            }
            
            html.push_str("</ul></section>");
        }
        
        html.push_str("</body></html>");
        
        group.throughput(Throughput::Elements(level as u64));
        group.bench_with_input(
            BenchmarkId::new("document_complexity", level),
            &html,
            |b, html| {
                b.iter(|| {
                    let mut processor = DocumentProcessor::new().unwrap();
                    black_box(processor.html_to_pdf(black_box(html))).unwrap()
                })
            }
        );
    }
    
    group.finish();
}

/// Benchmark configuration impact
fn bench_configuration_impact(c: &mut Criterion) {
    let mut group = c.benchmark_group("configuration_impact");
    
    let html = BenchmarkDocuments::simple_html();
    
    // Different configurations to test
    let configs = vec![
        ("default", Config::default()),
        ("high_dpi", Config::builder().dpi(300.0).build().unwrap()),
        ("large_viewport", Config::builder().viewport(1920.0, 1080.0).build().unwrap()),
        ("optimized", Config::builder()
            .dpi(96.0)
            .viewport(800.0, 600.0)
            .build().unwrap()),
    ];
    
    for (name, config) in configs {
        group.bench_with_input(BenchmarkId::new("config", name), &config, |b, config| {
            b.iter(|| {
                let mut processor = DocumentProcessor::with_config(config.clone()).unwrap();
                black_box(processor.html_to_pdf(black_box(html))).unwrap()
            })
        });
    }
    
    group.finish();
}

/// Benchmark document builder API
fn bench_document_builder(c: &mut Criterion) {
    let mut group = c.benchmark_group("document_builder");
    
    let html = BenchmarkDocuments::simple_html();
    let css = BenchmarkDocuments::simple_css();
    
    group.bench_function("builder_api", |b| {
        b.iter(|| {
            black_box(DocumentBuilder::new()
                .html(black_box(html))
                .css(black_box(css))
                .viewport(layout::Viewport::new(800.0, 600.0))
                .font_family("Arial")
                .font_size(12.0)
                .build()).unwrap()
        })
    });
    
    group.finish();
}

/// Benchmark CSS complexity impact
fn bench_css_complexity(c: &mut Criterion) {
    let mut group = c.benchmark_group("css_complexity");
    
    let html = "<html><head><title>CSS Test</title></head><body><div class=\"container\"><h1 class=\"title\">Title</h1><p class=\"content\">Content</p></div></body></html>";
    
    // Different CSS complexity levels
    let css_styles = vec![
        ("minimal", "h1 { color: red; }"),
        ("basic", "h1 { color: red; font-size: 24px; } p { margin: 10px; }"),
        ("moderate", "body { font-family: Arial; } .container { margin: 20px; padding: 10px; } h1 { color: red; font-size: 24px; } p { margin: 10px; line-height: 1.5; }"),
        ("complex", "body { font-family: Arial, sans-serif; margin: 0; padding: 20px; } .container { max-width: 800px; margin: 0 auto; padding: 20px; border: 1px solid #ddd; border-radius: 5px; } h1 { color: #333; font-size: 2em; margin-bottom: 20px; text-align: center; } p { color: #666; line-height: 1.6; margin: 15px 0; }"),
    ];
    
    for (name, css) in css_styles {
        group.bench_with_input(BenchmarkId::new("css_complexity", name), css, |b, css| {
            b.iter(|| {
                let mut processor = DocumentProcessor::new().unwrap();
                black_box(processor.html_css_to_pdf(black_box(html), black_box(css))).unwrap()
            })
        });
    }
    
    group.finish();
}

/// Benchmark performance regression
fn bench_performance_regression(c: &mut Criterion) {
    let mut group = c.benchmark_group("performance_regression");
    
    // This benchmark serves as a baseline for detecting performance regressions
    let html = BenchmarkDocuments::simple_html();
    
    group.bench_function("baseline_simple", |b| {
        b.iter(|| {
            let mut processor = DocumentProcessor::new().unwrap();
            black_box(processor.html_to_pdf(black_box(html))).unwrap()
        })
    });
    
    let complex_html = BenchmarkDocuments::complex_html();
    
    group.bench_function("baseline_complex", |b| {
        b.iter(|| {
            let mut processor = DocumentProcessor::new().unwrap();
            black_box(processor.html_to_pdf(black_box(&complex_html))).unwrap()
        })
    });
    
    group.finish();
}

criterion_group!(
    benches,
    bench_end_to_end_conversion,
    bench_dpi_performance,
    bench_viewport_performance,
    bench_memory_patterns,
    bench_scalability,
    bench_configuration_impact,
    bench_document_builder,
    bench_css_complexity,
    bench_performance_regression
);

criterion_main!(benches);