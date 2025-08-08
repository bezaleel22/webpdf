//! Custom font loading and typography example
//! Author: @bezaleel22
//! Created: 2024-12-24

use webpdf::prototype::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Custom Fonts and Typography Example ===");
    
    let html = r#"
        <div class="document">
            <h1>Typography Showcase</h1>
            
            <section class="font-demo">
                <h2>Default System Fonts</h2>
                <p class="serif">This text uses serif fonts (Times New Roman family)</p>
                <p class="sans-serif">This text uses sans-serif fonts (Arial family)</p>
                <p class="monospace">This text uses monospace fonts (Courier New family)</p>
            </section>
            
            <section class="weight-demo">
                <h2>Font Weights</h2>
                <p class="light">Light weight text (300)</p>
                <p class="normal">Normal weight text (400)</p>
                <p class="medium">Medium weight text (500)</p>
                <p class="semibold">Semi-bold weight text (600)</p>
                <p class="bold">Bold weight text (700)</p>
                <p class="extrabold">Extra-bold weight text (800)</p>
            </section>
            
            <section class="style-demo">
                <h2>Font Styles</h2>
                <p class="normal-style">Normal style text</p>
                <p class="italic">Italic style text</p>
                <p class="oblique">Oblique style text</p>
            </section>
            
            <section class="size-demo">
                <h2>Font Sizes</h2>
                <p class="size-10">10px font size</p>
                <p class="size-12">12px font size</p>
                <p class="size-14">14px font size (default)</p>
                <p class="size-16">16px font size</p>
                <p class="size-18">18px font size</p>
                <p class="size-24">24px font size</p>
                <p class="size-32">32px font size</p>
            </section>
            
            <section class="decoration-demo">
                <h2>Text Decorations</h2>
                <p class="underline">Underlined text</p>
                <p class="overline">Overlined text</p>
                <p class="line-through">Strikethrough text</p>
                <p class="no-decoration">Text with no decoration</p>
            </section>
            
            <section class="transform-demo">
                <h2>Text Transformations</h2>
                <p class="uppercase">uppercase text transformation</p>
                <p class="lowercase">LOWERCASE TEXT TRANSFORMATION</p>
                <p class="capitalize">capitalize text transformation</p>
                <p class="none">No text transformation</p>
            </section>
            
            <section class="spacing-demo">
                <h2>Letter and Word Spacing</h2>
                <p class="letter-tight">Tight letter spacing</p>
                <p class="letter-normal">Normal letter spacing</p>
                <p class="letter-wide">Wide letter spacing</p>
                <p class="word-tight">Tight word spacing example text</p>
                <p class="word-normal">Normal word spacing example text</p>
                <p class="word-wide">Wide word spacing example text</p>
            </section>
            
            <section class="line-height-demo">
                <h2>Line Heights</h2>
                <div class="line-height-container">
                    <p class="line-tight">Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation.</p>
                    <p class="line-normal">Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation.</p>
                    <p class="line-loose">Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation.</p>
                </div>
            </section>
        </div>
    "#;
    
    let css = r#"
        .document {
            font-family: Arial, sans-serif;
            padding: 20px;
            max-width: 800px;
            margin: 0 auto;
            line-height: 1.6;
        }
        
        h1 {
            color: #2c3e50;
            text-align: center;
            font-size: 36px;
            margin-bottom: 30px;
            border-bottom: 3px solid #3498db;
            padding-bottom: 15px;
        }
        
        h2 {
            color: #34495e;
            font-size: 20px;
            margin-top: 30px;
            margin-bottom: 15px;
            border-bottom: 1px solid #bdc3c7;
            padding-bottom: 8px;
        }
        
        section {
            margin-bottom: 30px;
            padding: 20px;
            border: 1px solid #ecf0f1;
            border-radius: 8px;
            background: #f8f9fa;
        }
        
        /* Font Family Demos */
        .serif {
            font-family: "Times New Roman", Times, serif;
            font-size: 16px;
        }
        
        .sans-serif {
            font-family: Arial, Helvetica, sans-serif;
            font-size: 16px;
        }
        
        .monospace {
            font-family: "Courier New", Courier, monospace;
            font-size: 16px;
        }
        
        /* Font Weight Demos */
        .light {
            font-weight: 300;
            font-size: 16px;
        }
        
        .normal {
            font-weight: 400;
            font-size: 16px;
        }
        
        .medium {
            font-weight: 500;
            font-size: 16px;
        }
        
        .semibold {
            font-weight: 600;
            font-size: 16px;
        }
        
        .bold {
            font-weight: 700;
            font-size: 16px;
        }
        
        .extrabold {
            font-weight: 800;
            font-size: 16px;
        }
        
        /* Font Style Demos */
        .normal-style {
            font-style: normal;
            font-size: 16px;
        }
        
        .italic {
            font-style: italic;
            font-size: 16px;
        }
        
        .oblique {
            font-style: oblique;
            font-size: 16px;
        }
        
        /* Font Size Demos */
        .size-10 { font-size: 10px; }
        .size-12 { font-size: 12px; }
        .size-14 { font-size: 14px; }
        .size-16 { font-size: 16px; }
        .size-18 { font-size: 18px; }
        .size-24 { font-size: 24px; }
        .size-32 { font-size: 32px; }
        
        /* Text Decoration Demos */
        .underline {
            text-decoration: underline;
            font-size: 16px;
        }
        
        .overline {
            text-decoration: overline;
            font-size: 16px;
        }
        
        .line-through {
            text-decoration: line-through;
            font-size: 16px;
        }
        
        .no-decoration {
            text-decoration: none;
            font-size: 16px;
        }
        
        /* Text Transform Demos */
        .uppercase {
            text-transform: uppercase;
            font-size: 16px;
        }
        
        .lowercase {
            text-transform: lowercase;
            font-size: 16px;
        }
        
        .capitalize {
            text-transform: capitalize;
            font-size: 16px;
        }
        
        .none {
            text-transform: none;
            font-size: 16px;
        }
        
        /* Spacing Demos */
        .letter-tight {
            letter-spacing: -1px;
            font-size: 16px;
        }
        
        .letter-normal {
            letter-spacing: normal;
            font-size: 16px;
        }
        
        .letter-wide {
            letter-spacing: 3px;
            font-size: 16px;
        }
        
        .word-tight {
            word-spacing: -2px;
            font-size: 16px;
        }
        
        .word-normal {
            word-spacing: normal;
            font-size: 16px;
        }
        
        .word-wide {
            word-spacing: 8px;
            font-size: 16px;
        }
        
        /* Line Height Demos */
        .line-height-container p {
            font-size: 14px;
            margin-bottom: 15px;
            padding: 10px;
            border-left: 3px solid #3498db;
            background: white;
        }
        
        .line-tight {
            line-height: 1.2;
        }
        
        .line-normal {
            line-height: 1.6;
        }
        
        .line-loose {
            line-height: 2.0;
        }
        
        /* General paragraph styling */
        p {
            margin: 10px 0;
            color: #2c3e50;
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
    let output_path = "fonts_typography.pdf";
    pdf_renderer::render_layout_to_pdf(&layout_tree, &computed_styles, output_path)?;
    
    println!("Typography PDF generated successfully: {}", output_path);
    println!("Features demonstrated:");
    println!("- System font families (serif, sans-serif, monospace)");
    println!("- Font weights (300-800)");
    println!("- Font styles (normal, italic, oblique)");
    println!("- Font sizes (10px-32px)");
    println!("- Text decorations (underline, overline, strikethrough)");
    println!("- Text transformations (uppercase, lowercase, capitalize)");
    println!("- Letter and word spacing");
    println!("- Line height variations");
    Ok(())
}