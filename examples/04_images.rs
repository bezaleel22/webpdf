//! Image handling example
//! Author: @bezaleel22
//! Created: 2024-12-24

use webpdf::prototype::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let html = r#"
        <div class="gallery">
            <h1>Image Gallery</h1>
            
            <div class="image-grid">
                <figure class="image-item">
                    <img src="examples/images/photo1.jpg" 
                         alt="Landscape 1"
                         class="landscape" />
                    <figcaption>Beautiful Landscape</figcaption>
                </figure>
                
                <figure class="image-item">
                    <img src="data:image/png;base64,..." 
                         alt="Embedded image"
                         class="embedded" />
                    <figcaption>Embedded Base64 Image</figcaption>
                </figure>
                
                <figure class="image-item">
                    <img src="https://example.com/image.jpg" 
                         alt="Remote image"
                         class="remote" />
                    <figcaption>Remote Image</figcaption>
                </figure>
            </div>
        </div>
    "#;

    let css = r#"
        .gallery {
            padding: 20px;
            font-family: "Arial", sans-serif;
        }
        
        h1 {
            color: #2c3e50;
            text-align: center;
            margin-bottom: 30px;
        }
        
        .image-grid {
            display: grid;
            grid-template-columns: repeat(2, 1fr);
            gap: 20px;
            margin: 20px 0;
        }
        
        .image-item {
            text-align: center;
        }
        
        .image-item img {
            max-width: 100%;
            height: auto;
            border-radius: 8px;
            box-shadow: 0 4px 8px rgba(0,0,0,0.1);
        }
        
        .image-item figcaption {
            margin-top: 10px;
            color: #666;
            font-style: italic;
        }
        
        .landscape {
            aspect-ratio: 16/9;
            object-fit: cover;
        }
        
        .embedded {
            max-height: 300px;
        }
        
        .remote {
            border: 2px solid #3498db;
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
    let output_path = "images.pdf";
    pdf_renderer::render_layout_to_pdf(&layout_tree, &computed_styles, output_path)?;
    
    println!("PDF generated successfully: {}", output_path);
    println!("Note: Image loading from external sources is not yet implemented in this prototype");
    Ok(())
}