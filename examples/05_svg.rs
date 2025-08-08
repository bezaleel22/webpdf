//! SVG to PDF conversion example
//! Author: @bezaleel22
//! Created: 2024-12-24

use webpdf::prototype::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== SVG to PDF Conversion Example ===");
    
    // HTML with simple SVG content
    let html = r#"
        <div class="container">
            <h1>SVG Graphics Example</h1>
            <div class="svg-container">
                <p>SVG graphics would be rendered here in a full implementation.</p>
                <div class="placeholder-svg">
                    <div class="blue-rect">Blue Rectangle</div>
                    <div class="red-circle">Red Circle</div>
                    <div class="green-line">Green Curved Line</div>
                </div>
            </div>
            <p>This demonstrates SVG graphics embedded in PDF documents.</p>
        </div>
    "#;
    
    let css = r#"
        .container {
            font-family: Arial, sans-serif;
            padding: 20px;
            max-width: 600px;
        }
        
        h1 {
            color: #2c3e50;
            text-align: center;
            margin-bottom: 30px;
        }
        
        .svg-container {
            text-align: center;
            margin: 20px 0;
            border: 1px solid #ddd;
            padding: 20px;
            border-radius: 8px;
            background: #f9f9f9;
        }
        
        .placeholder-svg {
            margin: 20px 0;
            height: 200px;
            display: flex;
            align-items: center;
            justify-content: space-around;
        }
        
        .blue-rect {
            width: 100px;
            height: 60px;
            background: #3498db;
            border: 2px solid #2c3e50;
            display: flex;
            align-items: center;
            justify-content: center;
            color: white;
            font-size: 10px;
        }
        
        .red-circle {
            width: 80px;
            height: 80px;
            background: #e74c3c;
            border: 2px solid #c0392b;
            border-radius: 50%;
            display: flex;
            align-items: center;
            justify-content: center;
            color: white;
            font-size: 10px;
        }
        
        .green-line {
            width: 100px;
            height: 4px;
            background: #27ae60;
            border-radius: 2px;
            position: relative;
        }
        
        p {
            color: #333;
            line-height: 1.6;
            text-align: center;
            margin-top: 20px;
        }
    "#;
    
    // Parse HTML and CSS
    let dom = dom_parser::parse_html_from_string(&html);
    let document_node = dom.document;
    
    // Parse CSS rules
    let css_rules = css_parser::parse_css_with_specificity(css);
    
    // Compute styles
    let computed_styles = style_cascade::compute_styles_for_elements(&document_node, &css_rules);
    
    // Build layout tree
    let layout_tree = taffy_layout::build_taffy_tree(&document_node, &computed_styles);
    
    // Render to PDF
    pdf_renderer::render_layout_to_pdf(&layout_tree, &computed_styles, "svg_example.pdf")?;
    
    println!("SVG example PDF generated successfully: svg_example.pdf");
    println!("Note: This example shows CSS-based graphics as a placeholder for full SVG support");
    Ok(())
}