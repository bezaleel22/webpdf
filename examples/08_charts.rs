//! Example demonstrating chart generation and visualization in PDFs
//! Author: bezaleel22
//! Created: 2024-12-24

use webpdf::prototype::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let html = r#"
        <div class="report">
            <h1>Sales Report 2024</h1>
            
            <!-- Bar Chart -->
            <div class="chart-container">
                <h2>Monthly Sales</h2>
                <div class="chart" 
                     data-type="bar"
                     data-values="[45000,52000,59000,61000,65000,72000]"
                     data-labels="['Jan','Feb','Mar','Apr','May','Jun']">
                </div>
            </div>

            <!-- Line Chart -->
            <div class="chart-container">
                <h2>Growth Trend</h2>
                <div class="chart" 
                     data-type="line"
                     data-values="[100,120,115,130,145,160]"
                     data-labels="['Q1','Q2','Q3','Q4','Q5','Q6']">
                </div>
            </div>

            <!-- Pie Chart -->
            <div class="chart-container">
                <h2>Revenue Distribution</h2>
                <div class="chart" 
                     data-type="pie"
                     data-values="[30,25,20,15,10]"
                     data-labels="['Product A','Product B','Product C','Product D','Other']">
                </div>
            </div>
        </div>
    "#;

    let css = r#"
        .report {
            padding: 20px;
            font-family: "Arial", sans-serif;
        }

        h1 {
            color: #2c3e50;
            text-align: center;
            margin-bottom: 30px;
        }

        .chart-container {
            margin: 40px 0;
            padding: 20px;
            border: 1px solid #e0e0e0;
            border-radius: 8px;
            background: #ffffff;
        }

        h2 {
            color: #34495e;
            margin-bottom: 20px;
        }

        .chart {
            height: 300px;
            margin: 20px 0;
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
    let output_path = "charts_example.pdf";
    pdf_renderer::render_layout_to_pdf(&layout_tree, &computed_styles, output_path)?;
    
    println!("Charts PDF generated successfully: {}", output_path);
    println!("Note: Chart rendering is placeholder in this prototype implementation");
    Ok(())
}