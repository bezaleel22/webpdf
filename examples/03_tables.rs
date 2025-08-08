//! Advanced table creation example
//! Author: @bezaleel22
//! Created: 2024-12-24

use webpdf::prototype::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let html = r#"
        <div class="container">
            <h1>Sales Report 2024</h1>
            
            <table class="data-table">
                <colgroup>
                    <col style="width: 20%" />
                    <col style="width: 20%" />
                    <col style="width: 20%" />
                    <col style="width: 20%" />
                    <col style="width: 20%" />
                </colgroup>
                
                <thead>
                    <tr>
                        <th>Product</th>
                        <th>Q1</th>
                        <th>Q2</th>
                        <th>Q3</th>
                        <th>Q4</th>
                    </tr>
                </thead>
                
                <tbody>
                    <tr>
                        <td>Product A</td>
                        <td class="number">150,000</td>
                        <td class="number">165,000</td>
                        <td class="number">180,000</td>
                        <td class="number">195,000</td>
                    </tr>
                    <tr>
                        <td>Product B</td>
                        <td class="number">85,000</td>
                        <td class="number">90,000</td>
                        <td class="number">95,000</td>
                        <td class="number">100,000</td>
                    </tr>
                </tbody>
                
                <tfoot>
                    <tr class="total">
                        <td>Total</td>
                        <td class="number">235,000</td>
                        <td class="number">255,000</td>
                        <td class="number">275,000</td>
                        <td class="number">295,000</td>
                    </tr>
                </tfoot>
            </table>
        </div>
    "#;

    let css = r#"
        .container {
            padding: 20px;
            font-family: "Arial", sans-serif;
        }
        
        h1 {
            color: #2c3e50;
            text-align: center;
            margin-bottom: 30px;
        }
        
        .data-table {
            width: 100%;
            border-collapse: collapse;
            margin: 20px 0;
        }
        
        .data-table th,
        .data-table td {
            padding: 12px;
            text-align: left;
            border: 1px solid #ddd;
        }
        
        .data-table thead th {
            background: #f8f9fa;
            border-bottom: 2px solid #dee2e6;
            font-weight: bold;
        }
        
        .data-table .number {
            text-align: right;
            font-family: "Courier New", monospace;
        }
        
        .data-table tbody tr:nth-child(even) {
            background: #f8f9fa;
        }
        
        .data-table tbody tr:hover {
            background: #e9ecef;
        }
        
        .data-table .total {
            font-weight: bold;
            background: #e9ecef;
        }
        
        .data-table tfoot td {
            border-top: 2px solid #dee2e6;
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
    let output_path = "tables.pdf";
    pdf_renderer::render_layout_to_pdf(&layout_tree, &computed_styles, output_path)?;
    
    println!("PDF generated successfully: {}", output_path);
    Ok(())
}