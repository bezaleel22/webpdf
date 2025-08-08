//! Simple test example to verify core functionality
//! This bypasses DocumentBuilder to test the core pipeline directly

use webpdf::legacy_compat::core::html_to_pdf;
use webpdf::utils::WebPdfResult;

fn main() -> WebPdfResult<()> {
    println!("Testing core PDF generation...");

    let simple_html = r#"
        <html>
        <body>
            <h1>Simple Test</h1>
            <p>This is a basic test to verify core functionality.</p>
        </body>
        </html>
    "#;

    match html_to_pdf(simple_html) {
        Ok(pdf_bytes) => {
            std::fs::write("simple_test.pdf", &pdf_bytes)?;
            println!(
                "✓ Successfully created simple_test.pdf ({} bytes)",
                pdf_bytes.len()
            );
            Ok(())
        }
        Err(e) => {
            println!("✗ Error: {}", e);
            Err(e)
        }
    }
}
