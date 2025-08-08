//! CSS Positioning Example (absolute, relative, fixed)
//! Author: @bezaleel22
//! Created: 2024-12-24

use webpdf::prototype::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== CSS Positioning Example ===");
    
    let html = r#"
        <div class="container">
            <h1>CSS Positioning Demonstration</h1>
            
            <section class="relative-example">
                <h2>Relative Positioning</h2>
                <div class="relative-container">
                    <div class="box normal">Normal Flow</div>
                    <div class="box relative">Relative (+20px top, +30px left)</div>
                    <div class="box normal">Normal Flow</div>
                </div>
            </section>
            
            <section class="absolute-example">
                <h2>Absolute Positioning</h2>
                <div class="absolute-container">
                    <div class="box normal">Normal Flow</div>
                    <div class="box absolute top-left">Absolute Top-Left</div>
                    <div class="box absolute top-right">Absolute Top-Right</div>
                    <div class="box absolute bottom-center">Absolute Bottom-Center</div>
                    <div class="box normal">Normal Flow Continues</div>
                </div>
            </section>
            
            <section class="fixed-example">
                <h2>Fixed Positioning</h2>
                <div class="fixed-container">
                    <div class="box normal">Content flows normally around fixed elements</div>
                    <div class="box fixed-header">Fixed Header</div>
                    <div class="box normal">More content here</div>
                    <div class="box fixed-sidebar">Fixed Sidebar</div>
                    <div class="box normal">Additional content</div>
                </div>
            </section>
            
            <section class="z-index-example">
                <h2>Z-Index Layering</h2>
                <div class="z-container">
                    <div class="layer layer-1">Layer 1 (z-index: 1)</div>
                    <div class="layer layer-2">Layer 2 (z-index: 2)</div>
                    <div class="layer layer-3">Layer 3 (z-index: 3)</div>
                </div>
            </section>
            
            <section class="sticky-example">
                <h2>Sticky Positioning</h2>
                <div class="sticky-container">
                    <div class="sticky-header">Sticky Header (top: 0)</div>
                    <div class="content-block">Content Block 1</div>
                    <div class="content-block">Content Block 2</div>
                    <div class="content-block">Content Block 3</div>
                </div>
            </section>
        </div>
    "#;
    
    let css = r#"
        .container {
            font-family: Arial, sans-serif;
            padding: 20px;
            max-width: 800px;
            margin: 0 auto;
        }
        
        h1 {
            color: #2c3e50;
            text-align: center;
            margin-bottom: 30px;
        }
        
        h2 {
            color: #34495e;
            border-bottom: 2px solid #3498db;
            padding-bottom: 10px;
            margin: 30px 0 20px 0;
        }
        
        section {
            margin-bottom: 40px;
            border: 1px solid #ddd;
            border-radius: 8px;
            padding: 20px;
            background: #f9f9f9;
        }
        
        .box {
            padding: 15px;
            margin: 10px;
            border-radius: 5px;
            color: white;
            font-weight: bold;
            text-align: center;
            width: 200px;
            height: 40px;
            display: inline-block;
        }
        
        .normal {
            background: #95a5a6;
            position: static;
        }
        
        /* Relative Positioning */
        .relative-container {
            position: relative;
            height: 120px;
            background: #ecf0f1;
            padding: 10px;
            border: 2px dashed #bdc3c7;
        }
        
        .relative {
            background: #3498db;
            position: relative;
            top: 20px;
            left: 30px;
        }
        
        /* Absolute Positioning */
        .absolute-container {
            position: relative;
            height: 200px;
            background: #ecf0f1;
            padding: 10px;
            border: 2px dashed #bdc3c7;
        }
        
        .absolute {
            position: absolute;
            width: 150px;
            height: 30px;
            padding: 10px;
        }
        
        .top-left {
            background: #e74c3c;
            top: 10px;
            left: 10px;
        }
        
        .top-right {
            background: #2ecc71;
            top: 10px;
            right: 10px;
        }
        
        .bottom-center {
            background: #f39c12;
            bottom: 10px;
            left: 50%;
            transform: translateX(-50%);
        }
        
        /* Fixed Positioning */
        .fixed-container {
            position: relative;
            height: 250px;
            background: #ecf0f1;
            padding: 10px;
            border: 2px dashed #bdc3c7;
            overflow: hidden;
        }
        
        .fixed-header {
            position: fixed;
            background: #9b59b6;
            top: 0;
            left: 0;
            right: 0;
            height: 30px;
            z-index: 100;
            width: 100%;
        }
        
        .fixed-sidebar {
            position: fixed;
            background: #1abc9c;
            top: 50px;
            right: 0;
            width: 120px;
            height: 150px;
            z-index: 99;
        }
        
        /* Z-Index Layering */
        .z-container {
            position: relative;
            height: 200px;
            background: #ecf0f1;
            padding: 10px;
            border: 2px dashed #bdc3c7;
        }
        
        .layer {
            position: absolute;
            width: 150px;
            height: 100px;
            padding: 20px;
            border: 2px solid #fff;
        }
        
        .layer-1 {
            background: rgba(231, 76, 60, 0.8);
            top: 20px;
            left: 20px;
            z-index: 1;
        }
        
        .layer-2 {
            background: rgba(52, 152, 219, 0.8);
            top: 40px;
            left: 40px;
            z-index: 2;
        }
        
        .layer-3 {
            background: rgba(46, 204, 113, 0.8);
            top: 60px;
            left: 60px;
            z-index: 3;
        }
        
        /* Sticky Positioning */
        .sticky-container {
            height: 300px;
            background: #ecf0f1;
            padding: 10px;
            border: 2px dashed #bdc3c7;
            overflow-y: auto;
        }
        
        .sticky-header {
            position: sticky;
            top: 0;
            background: #e67e22;
            color: white;
            padding: 15px;
            margin-bottom: 10px;
            text-align: center;
            font-weight: bold;
            z-index: 10;
        }
        
        .content-block {
            background: #95a5a6;
            color: white;
            padding: 20px;
            margin: 10px 0;
            text-align: center;
            height: 60px;
        }
        
        /* Responsive adjustments */
        @media (max-width: 600px) {
            .box {
                width: 150px;
                font-size: 12px;
            }
            
            .absolute {
                width: 120px;
            }
            
            .layer {
                width: 120px;
                height: 80px;
                padding: 10px;
                font-size: 12px;
            }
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
    pdf_renderer::render_layout_to_pdf(&layout_tree, &computed_styles, "positioning_example.pdf")?;
    
    println!("CSS Positioning PDF generated successfully: positioning_example.pdf");
    println!("Features demonstrated:");
    println!("- Static positioning (normal flow)");
    println!("- Relative positioning (offset from normal position)");
    println!("- Absolute positioning (positioned relative to container)");
    println!("- Fixed positioning (positioned relative to viewport)");
    println!("- Z-index layering (stacking contexts)");
    println!("- Sticky positioning (hybrid relative/fixed)");
    Ok(())
}