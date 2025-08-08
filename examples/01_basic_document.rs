//! Basic PDF document creation example using New Document API
//! Author: @bezaleel22
//! Created: 2024-12-24
//! Updated: 2025-01-06 - Migrated to use new document API architecture

use webpdf::{DocumentBuilder, WebPdfResult, Viewport};

fn main() -> WebPdfResult<()> {
    println!("Creating PDF using New Document API...");

    // Define HTML content inline
    let html = r#"
        <!DOCTYPE html>
        <html>
        <head>
            <title>Basic Document</title>
            <style>
                body {
                    font-family: "Arial", sans-serif;
                    line-height: 1.6;
                    margin: 0;
                    padding: 40px;
                    max-width: 800px;
                    margin: 0 auto;
                }
                
                h1 {
                    color: #2c3e50;
                    border-bottom: 3px solid #3498db;
                    padding-bottom: 15px;
                    margin-bottom: 25px;
                    font-size: 2.5em;
                }
                
                h2 {
                    color: #34495e;
                    border-left: 4px solid #3498db;
                    padding-left: 15px;
                    margin-top: 30px;
                    margin-bottom: 15px;
                }
                
                p {
                    color: #333;
                    margin: 15px 0;
                    font-size: 1.1em;
                }
                
                strong {
                    color: #e74c3c;
                }
                
                .features {
                    background: #ecf0f1;
                    padding: 20px;
                    border-radius: 8px;
                    margin-top: 30px;
                }
                
                ul {
                    list-style-type: none;
                    padding-left: 0;
                }
                
                li {
                    background: white;
                    margin: 10px 0;
                    padding: 12px 20px;
                    border-radius: 5px;
                    border-left: 4px solid #3498db;
                    border: 1px solid #e0e0e0;
                }

                .api-demo {
                    background: #f8f9fa;
                    padding: 20px;
                    border-radius: 8px;
                    margin: 20px 0;
                    border-left: 4px solid #28a745;
                }
            </style>
        </head>
        <body>
            <div class="document">
                <h1>Hello, PDF!</h1>
                <p>This is a basic PDF document generated using the <strong>new document API architecture</strong>.</p>
                <p>Created on: 2024-12-24</p>
                <p>Updated on: 2025-01-06</p>
                
                <div class="features">
                    <h2>New Architecture Features</h2>
                    <ul>
                        <li>Modern document builder pattern</li>
                        <li>Enhanced error handling and validation</li>
                        <li>Improved performance and memory efficiency</li>
                        <li>Flexible configuration system</li>
                        <li>Comprehensive HTML/CSS support</li>
                    </ul>
                </div>

                <div class="api-demo">
                    <h2>API Demonstration</h2>
                    <p>This example demonstrates the new DocumentBuilder API which provides:</p>
                    <ul>
                        <li>Fluent builder interface</li>
                        <li>Type-safe configuration</li>
                        <li>Comprehensive validation</li>
                        <li>Performance optimization</li>
                    </ul>
                </div>
            </div>
        </body>
        </html>
    "#;

    // Method 1: Basic document creation using new API
    println!("Method 1: Simple document creation with DocumentBuilder");
    let pdf_bytes = DocumentBuilder::new()
        .html(html)
        .build()?;
    std::fs::write("basic_document.pdf", &pdf_bytes)?;
    println!("✓ Created basic_document.pdf ({} bytes)", pdf_bytes.len());

    // Method 2: Enhanced configuration
    println!("\nMethod 2: Enhanced configuration");
    let enhanced_pdf = DocumentBuilder::new()
        .html(html)
        .viewport(Viewport::new(1024.0, 768.0))
        .dpi(150.0)
        .build()?;
    std::fs::write("basic_document_enhanced.pdf", &enhanced_pdf)?;
    println!("✓ Created basic_document_enhanced.pdf ({} bytes)", enhanced_pdf.len());

    // Method 3: Minimal example with inline styles
    println!("\nMethod 3: Minimal example");
    let minimal_html = r#"
        <html>
        <body style="font-family: Arial, sans-serif; padding: 40px;">
            <h1 style="color: navy; text-align: center; border-bottom: 2px solid #ddd;">Quick PDF</h1>
            <p style="text-align: center; font-size: 1.2em;">Generated with WebPDF new architecture</p>
            <div style="background: #f0f8ff; padding: 20px; border-radius: 8px; margin: 20px 0;">
                <p style="margin: 0;"><strong>Key Benefits:</strong></p>
                <ul style="margin: 10px 0;">
                    <li>High performance rendering</li>
                    <li>Modern CSS support</li>
                    <li>Robust error handling</li>
                </ul>
            </div>
        </body>
        </html>
    "#;

    let minimal_pdf = DocumentBuilder::new()
        .html(minimal_html)
        .build()?;
    std::fs::write("basic_document_minimal.pdf", &minimal_pdf)?;
    println!("✓ Created basic_document_minimal.pdf ({} bytes)", minimal_pdf.len());

    println!("\n🎉 All PDF documents generated successfully!");
    println!("Generated files:");
    println!("  - basic_document.pdf (main example)");
    println!("  - basic_document_enhanced.pdf (with enhanced configuration)");
    println!("  - basic_document_minimal.pdf (minimal example)");

    println!("\n📊 Example demonstrates:");
    println!("  ✓ New DocumentBuilder API");
    println!("  ✓ Fluent builder pattern");
    println!("  ✓ Enhanced error handling");
    println!("  ✓ Flexible configuration");
    println!("  ✓ Modern HTML/CSS support");
    println!("  ✓ Performance optimizations");

    Ok(())
}