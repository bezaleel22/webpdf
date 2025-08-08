//! Example demonstrating interactive charts with tooltips and links
//! Author: bezaleel22
//! Created: 2024-12-24

use webpdf::prototype::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let html = r#"
        <div class="dashboard">
            <h1>Interactive Sales Dashboard</h1>
            
            <!-- Interactive Bar Chart with Tooltips -->
            <div class="chart-container">
                <h2>Regional Sales Performance</h2>
                <div class="interactive-chart" 
                     data-type="bar"
                     data-values="[
                        {'value': 85000, 'tooltip': 'North: $85,000\nGrowth: +15%'},
                        {'value': 67000, 'tooltip': 'South: $67,000\nGrowth: +8%'},
                        {'value': 93000, 'tooltip': 'East: $93,000\nGrowth: +21%'},
                        {'value': 78000, 'tooltip': 'West: $78,000\nGrowth: +12%'}
                     ]"
                     data-labels="['North','South','East','West']">
                </div>
            </div>

            <!-- Interactive Line Chart with Links -->
            <div class="chart-container">
                <h2>Quarterly Trends</h2>
                <div class="interactive-chart" 
                     data-type="line"
                     data-values="[
                        {'value': 100, 'link': 'details/q1'},
                        {'value': 120, 'link': 'details/q2'},
                        {'value': 115, 'link': 'details/q3'},
                        {'value': 140, 'link': 'details/q4'}
                     ]"
                     data-labels="['Q1','Q2','Q3','Q4']">
                </div>
            </div>
        </div>
    "#;

    let css = r#"
        .dashboard {
            padding: 30px;
            font-family: "Arial", sans-serif;
            background: #f8f9fa;
        }

        h1 {
            color: #2c3e50;
            text-align: center;
            margin-bottom: 40px;
        }

        .chart-container {
            margin: 40px auto;
            padding: 25px;
            border-radius: 10px;
            background: white;
            box-shadow: 0 2px 10px rgba(0,0,0,0.1);
            max-width: 800px;
        }

        .interactive-chart {
            height: 400px;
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
    let output_path = "interactive_charts.pdf";
    pdf_renderer::render_layout_to_pdf(&layout_tree, &computed_styles, output_path)?;
    
    println!("Interactive charts PDF generated successfully: {}", output_path);
    println!("Note: Interactive features are placeholders in this prototype implementation");
    Ok(())
}