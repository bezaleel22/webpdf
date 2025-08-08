//! CSS Print Media Queries and Page Formatting Example
//! Author: @bezaleel22
//! Created: 2024-12-24

use webpdf::prototype::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== CSS Print Media and Page Formatting Example ===");
    
    let html = r#"
        <div class="document">
            <header class="page-header">
                <h1>Annual Report 2024</h1>
                <div class="header-info">Confidential Document</div>
            </header>
            
            <main class="content">
                <section class="executive-summary">
                    <h2>Executive Summary</h2>
                    <p>This document demonstrates CSS print media queries and page formatting features for PDF generation.</p>
                    <p>Print-specific styles control page breaks, margins, headers, and footers.</p>
                </section>
                
                <section class="financial-data page-break-before">
                    <h2>Financial Overview</h2>
                    <table class="data-table">
                        <thead>
                            <tr>
                                <th>Quarter</th>
                                <th>Revenue</th>
                                <th>Profit</th>
                                <th>Growth</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr>
                                <td>Q1 2024</td>
                                <td>$1,250,000</td>
                                <td>$187,500</td>
                                <td>+12%</td>
                            </tr>
                            <tr>
                                <td>Q2 2024</td>
                                <td>$1,400,000</td>
                                <td>$210,000</td>
                                <td>+15%</td>
                            </tr>
                            <tr>
                                <td>Q3 2024</td>
                                <td>$1,320,000</td>
                                <td>$198,000</td>
                                <td>+8%</td>
                            </tr>
                            <tr>
                                <td>Q4 2024</td>
                                <td>$1,580,000</td>
                                <td>$237,000</td>
                                <td>+18%</td>
                            </tr>
                        </tbody>
                    </table>
                </section>
                
                <section class="charts page-break-before">
                    <h2>Performance Charts</h2>
                    <div class="chart-placeholder">
                        <p>[Chart: Revenue Growth Trend]</p>
                        <div class="mock-chart">
                            <div class="bar" style="height: 60px;">Q1</div>
                            <div class="bar" style="height: 80px;">Q2</div>
                            <div class="bar" style="height: 70px;">Q3</div>
                            <div class="bar" style="height: 90px;">Q4</div>
                        </div>
                    </div>
                </section>
            </main>
            
            <footer class="page-footer">
                <div class="footer-content">
                    <span class="page-number">Page 1</span>
                    <span class="footer-text">© 2024 Company Name - Confidential</span>
                </div>
            </footer>
        </div>
    "#;
    
    let css = r#"
        /* General document styles */
        .document {
            font-family: "Times New Roman", serif;
            line-height: 1.6;
            color: #333;
            max-width: 800px;
            margin: 0 auto;
        }
        
        /* Print-specific styles */
        @media print {
            .document {
                margin: 0;
                max-width: none;
            }
            
            .page-header {
                position: fixed;
                top: 0;
                left: 0;
                right: 0;
                height: 60px;
                background: #f8f9fa;
                border-bottom: 2px solid #dee2e6;
                padding: 15px 20px;
                margin-bottom: 20px;
            }
            
            .page-footer {
                position: fixed;
                bottom: 0;
                left: 0;
                right: 0;
                height: 40px;
                background: #f8f9fa;
                border-top: 1px solid #dee2e6;
                padding: 10px 20px;
            }
            
            .content {
                margin-top: 80px;
                margin-bottom: 60px;
                padding: 0 20px;
            }
            
            /* Page break controls */
            .page-break-before {
                page-break-before: always;
            }
            
            .page-break-after {
                page-break-after: always;
            }
            
            .no-page-break {
                page-break-inside: avoid;
            }
            
            /* Hide screen-only elements */
            .screen-only {
                display: none;
            }
        }
        
        /* Screen styles */
        @media screen {
            .print-only {
                display: none;
            }
            
            .page-header {
                background: #f8f9fa;
                border-bottom: 2px solid #dee2e6;
                padding: 20px;
                margin-bottom: 30px;
            }
            
            .content {
                padding: 0 20px;
            }
            
            .page-footer {
                background: #f8f9fa;
                border-top: 1px solid #dee2e6;
                padding: 15px 20px;
                margin-top: 30px;
            }
        }
        
        /* Common styles */
        h1 {
            color: #2c3e50;
            margin: 0;
            font-size: 24px;
        }
        
        h2 {
            color: #34495e;
            border-bottom: 2px solid #3498db;
            padding-bottom: 10px;
            margin-top: 30px;
        }
        
        .header-info {
            font-size: 12px;
            color: #666;
            margin-top: 5px;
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
        
        .data-table th {
            background: #f8f9fa;
            font-weight: bold;
        }
        
        .data-table tbody tr:nth-child(even) {
            background: #f9f9f9;
        }
        
        .chart-placeholder {
            text-align: center;
            margin: 30px 0;
        }
        
        .mock-chart {
            display: flex;
            justify-content: space-around;
            align-items: flex-end;
            height: 120px;
            margin: 20px 0;
            background: #f8f9fa;
            padding: 20px;
            border-radius: 8px;
        }
        
        .bar {
            width: 40px;
            background: #3498db;
            color: white;
            display: flex;
            align-items: flex-end;
            justify-content: center;
            padding-bottom: 5px;
            font-size: 12px;
        }
        
        .footer-content {
            display: flex;
            justify-content: space-between;
            align-items: center;
        }
        
        .page-number {
            font-weight: bold;
        }
        
        .footer-text {
            font-size: 12px;
            color: #666;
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
    pdf_renderer::render_layout_to_pdf(&layout_tree, &computed_styles, "print_media_example.pdf")?;
    
    println!("Print Media PDF generated successfully: print_media_example.pdf");
    println!("Features demonstrated:");
    println!("- CSS @media print queries");
    println!("- Fixed headers and footers");
    println!("- Page break controls");
    println!("- Print-specific styling");
    Ok(())
}