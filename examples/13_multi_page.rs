//! Multi-page documents with headers/footers, pagination and break-points
//! Author: @bezaleel22
//! Created: 2024-12-24

use webpdf::prototype::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Multi-page Document with Headers/Footers and Pagination ===");
    
    let html = r#"
        <div class="document">
            <!-- Page Header Template -->
            <header class="page-header">
                <div class="header-left">Annual Report 2024</div>
                <div class="header-center">Confidential</div>
                <div class="header-right">Page <span class="page-number">1</span></div>
            </header>
            
            <!-- Document Content -->
            <main class="document-content">
                <!-- Cover Page -->
                <section class="cover-page page-break-after">
                    <div class="cover-content">
                        <h1>Annual Report 2024</h1>
                        <h2>Company Overview and Financial Results</h2>
                        <div class="cover-details">
                            <p>Prepared by: Finance Department</p>
                            <p>Date: December 2024</p>
                            <p>Classification: Confidential</p>
                        </div>
                    </div>
                </section>
                
                <!-- Table of Contents -->
                <section class="toc page-break-after">
                    <h2>Table of Contents</h2>
                    <div class="toc-list">
                        <div class="toc-item">
                            <span class="toc-title">Executive Summary</span>
                            <span class="toc-dots">........................</span>
                            <span class="toc-page">3</span>
                        </div>
                        <div class="toc-item">
                            <span class="toc-title">Financial Overview</span>
                            <span class="toc-dots">........................</span>
                            <span class="toc-page">4</span>
                        </div>
                        <div class="toc-item">
                            <span class="toc-title">Performance Metrics</span>
                            <span class="toc-dots">........................</span>
                            <span class="toc-page">5</span>
                        </div>
                        <div class="toc-item">
                            <span class="toc-title">Future Outlook</span>
                            <span class="toc-dots">........................</span>
                            <span class="toc-page">6</span>
                        </div>
                    </div>
                </section>
                
                <!-- Executive Summary -->
                <section class="executive-summary page-break-before">
                    <h2>Executive Summary</h2>
                    <p>The year 2024 has been a remarkable period of growth and innovation for our company. We have achieved significant milestones across all business units and have positioned ourselves strongly for future expansion.</p>
                    
                    <h3>Key Achievements</h3>
                    <ul>
                        <li>Revenue increased by 25% compared to 2023</li>
                        <li>Successful launch of three new product lines</li>
                        <li>Expansion into five new international markets</li>
                        <li>Achievement of carbon neutrality goals</li>
                    </ul>
                    
                    <div class="highlight-box">
                        <p><strong>Financial Highlights:</strong> Total revenue of $15.2M with a net profit margin of 18.5%</p>
                    </div>
                    
                    <p>This strong performance reflects our commitment to innovation, customer satisfaction, and operational excellence. The strategies implemented throughout the year have delivered consistent results and established a solid foundation for continued growth.</p>
                </section>
                
                <!-- Financial Overview -->
                <section class="financial-overview page-break-before">
                    <h2>Financial Overview</h2>
                    
                    <h3>Quarterly Performance</h3>
                    <table class="financial-table no-page-break">
                        <thead>
                            <tr>
                                <th>Quarter</th>
                                <th>Revenue</th>
                                <th>Expenses</th>
                                <th>Net Profit</th>
                                <th>Margin</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr>
                                <td>Q1 2024</td>
                                <td>$3.2M</td>
                                <td>$2.6M</td>
                                <td>$0.6M</td>
                                <td>18.8%</td>
                            </tr>
                            <tr>
                                <td>Q2 2024</td>
                                <td>$3.8M</td>
                                <td>$3.1M</td>
                                <td>$0.7M</td>
                                <td>18.4%</td>
                            </tr>
                            <tr>
                                <td>Q3 2024</td>
                                <td>$4.1M</td>
                                <td>$3.3M</td>
                                <td>$0.8M</td>
                                <td>19.5%</td>
                            </tr>
                            <tr>
                                <td>Q4 2024</td>
                                <td>$4.1M</td>
                                <td>$3.2M</td>
                                <td>$0.9M</td>
                                <td>22.0%</td>
                            </tr>
                        </tbody>
                        <tfoot>
                            <tr class="total-row">
                                <td><strong>Total 2024</strong></td>
                                <td><strong>$15.2M</strong></td>
                                <td><strong>$12.2M</strong></td>
                                <td><strong>$3.0M</strong></td>
                                <td><strong>19.7%</strong></td>
                            </tr>
                        </tfoot>
                    </table>
                    
                    <h3>Year-over-Year Comparison</h3>
                    <div class="comparison-chart">
                        <div class="chart-bar">
                            <div class="bar-2023" style="height: 60px;">2023: $12.1M</div>
                            <div class="bar-2024" style="height: 75px;">2024: $15.2M</div>
                        </div>
                        <p class="chart-caption">Revenue Growth: +25.6%</p>
                    </div>
                </section>
                
                <!-- Performance Metrics -->
                <section class="performance-metrics page-break-before">
                    <h2>Performance Metrics</h2>
                    
                    <div class="metrics-grid">
                        <div class="metric-card">
                            <h4>Customer Satisfaction</h4>
                            <div class="metric-value">94%</div>
                            <div class="metric-change positive">+3% vs 2023</div>
                        </div>
                        
                        <div class="metric-card">
                            <h4>Employee Retention</h4>
                            <div class="metric-value">91%</div>
                            <div class="metric-change positive">+5% vs 2023</div>
                        </div>
                        
                        <div class="metric-card">
                            <h4>Market Share</h4>
                            <div class="metric-value">12.5%</div>
                            <div class="metric-change positive">+2.1% vs 2023</div>
                        </div>
                        
                        <div class="metric-card">
                            <h4>Innovation Index</h4>
                            <div class="metric-value">8.7/10</div>
                            <div class="metric-change positive">+0.8 vs 2023</div>
                        </div>
                    </div>
                    
                    <h3>Operational Excellence</h3>
                    <p>Our focus on operational excellence has yielded significant improvements across key performance indicators. The implementation of new technologies and process optimizations has enhanced efficiency while maintaining our commitment to quality.</p>
                    
                    <div class="no-page-break">
                        <h4>Key Operational Improvements:</h4>
                        <ul>
                            <li>Reduced production time by 15%</li>
                            <li>Decreased customer support response time to under 2 hours</li>
                            <li>Achieved 99.8% uptime across all systems</li>
                            <li>Implemented ISO 27001 security standards</li>
                        </ul>
                    </div>
                </section>
                
                <!-- Future Outlook -->
                <section class="future-outlook page-break-before">
                    <h2>Future Outlook</h2>
                    
                    <p>Looking ahead to 2025, we are optimistic about continued growth and expansion opportunities. Our strategic initiatives are well-positioned to capitalize on emerging market trends and technological advancements.</p>
                    
                    <h3>2025 Strategic Priorities</h3>
                    <ol>
                        <li><strong>Digital Transformation:</strong> Complete migration to cloud-based infrastructure</li>
                        <li><strong>Product Innovation:</strong> Launch of AI-powered product suite</li>
                        <li><strong>Market Expansion:</strong> Entry into three additional geographic markets</li>
                        <li><strong>Sustainability:</strong> Achieve net-zero carbon emissions by Q4 2025</li>
                    </ol>
                    
                    <div class="forecast-table no-page-break">
                        <h4>Financial Projections 2025</h4>
                        <table>
                            <thead>
                                <tr>
                                    <th>Metric</th>
                                    <th>2024 Actual</th>
                                    <th>2025 Target</th>
                                    <th>Growth</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td>Revenue</td>
                                    <td>$15.2M</td>
                                    <td>$19.5M</td>
                                    <td>+28%</td>
                                </tr>
                                <tr>
                                    <td>Net Profit</td>
                                    <td>$3.0M</td>
                                    <td>$4.2M</td>
                                    <td>+40%</td>
                                </tr>
                                <tr>
                                    <td>Margin</td>
                                    <td>19.7%</td>
                                    <td>21.5%</td>
                                    <td>+1.8pp</td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                    
                    <p>We remain committed to delivering value to our stakeholders while maintaining our position as an industry leader in innovation and sustainability.</p>
                </section>
            </main>
            
            <!-- Page Footer Template -->
            <footer class="page-footer">
                <div class="footer-left">© 2024 Company Name</div>
                <div class="footer-center">Confidential Document</div>
                <div class="footer-right">Generated: December 2024</div>
            </footer>
        </div>
    "#;
    
    let css = r#"
        /* Document Structure */
        .document {
            font-family: "Times New Roman", serif;
            line-height: 1.6;
            color: #333;
            font-size: 12px;
        }
        
        /* Page Setup */
        @page {
            size: A4;
            margin: 2cm 2cm 3cm 2cm;
        }
        
        /* Headers and Footers */
        .page-header {
            position: fixed;
            top: -1.5cm;
            left: 0;
            right: 0;
            height: 1cm;
            background: #f8f9fa;
            border-bottom: 1px solid #dee2e6;
            padding: 5px 10px;
            display: flex;
            justify-content: space-between;
            align-items: center;
            font-size: 10px;
            font-weight: bold;
        }
        
        .page-footer {
            position: fixed;
            bottom: -2cm;
            left: 0;
            right: 0;
            height: 1cm;
            background: #f8f9fa;
            border-top: 1px solid #dee2e6;
            padding: 5px 10px;
            display: flex;
            justify-content: space-between;
            align-items: center;
            font-size: 10px;
            color: #666;
        }
        
        /* Page Breaking */
        .page-break-before {
            page-break-before: always;
        }
        
        .page-break-after {
            page-break-after: always;
        }
        
        .no-page-break {
            page-break-inside: avoid;
        }
        
        /* Content Areas */
        .document-content {
            margin-top: 1.5cm;
            margin-bottom: 2cm;
        }
        
        /* Cover Page */
        .cover-page {
            text-align: center;
            height: 100vh;
            display: flex;
            align-items: center;
            justify-content: center;
        }
        
        .cover-content h1 {
            font-size: 36px;
            color: #2c3e50;
            margin-bottom: 20px;
        }
        
        .cover-content h2 {
            font-size: 24px;
            color: #34495e;
            margin-bottom: 40px;
            font-weight: normal;
        }
        
        .cover-details {
            margin-top: 60px;
            font-size: 14px;
            color: #666;
        }
        
        /* Table of Contents */
        .toc h2 {
            color: #2c3e50;
            border-bottom: 2px solid #3498db;
            padding-bottom: 10px;
        }
        
        .toc-list {
            margin-top: 30px;
        }
        
        .toc-item {
            display: flex;
            margin-bottom: 15px;
            font-size: 14px;
        }
        
        .toc-title {
            flex: 0 0 auto;
        }
        
        .toc-dots {
            flex: 1 1 auto;
            overflow: hidden;
            color: #999;
        }
        
        .toc-page {
            flex: 0 0 auto;
            margin-left: 10px;
            font-weight: bold;
        }
        
        /* Headings */
        h2 {
            color: #2c3e50;
            font-size: 20px;
            margin-top: 30px;
            margin-bottom: 15px;
            border-bottom: 2px solid #3498db;
            padding-bottom: 5px;
        }
        
        h3 {
            color: #34495e;
            font-size: 16px;
            margin-top: 25px;
            margin-bottom: 10px;
        }
        
        h4 {
            color: #34495e;
            font-size: 14px;
            margin-top: 20px;
            margin-bottom: 8px;
        }
        
        /* Tables */
        .financial-table,
        .forecast-table table {
            width: 100%;
            border-collapse: collapse;
            margin: 20px 0;
        }
        
        .financial-table th,
        .financial-table td,
        .forecast-table th,
        .forecast-table td {
            padding: 8px 12px;
            text-align: left;
            border: 1px solid #ddd;
        }
        
        .financial-table th,
        .forecast-table th {
            background: #f8f9fa;
            font-weight: bold;
            text-align: center;
        }
        
        .financial-table tbody tr:nth-child(even) {
            background: #f9f9f9;
        }
        
        .total-row {
            background: #e9ecef !important;
            font-weight: bold;
        }
        
        /* Metrics Grid */
        .metrics-grid {
            display: grid;
            grid-template-columns: repeat(2, 1fr);
            gap: 20px;
            margin: 25px 0;
        }
        
        .metric-card {
            border: 1px solid #ddd;
            border-radius: 8px;
            padding: 20px;
            text-align: center;
            background: #f8f9fa;
        }
        
        .metric-card h4 {
            margin: 0 0 10px 0;
            color: #666;
            font-size: 12px;
            text-transform: uppercase;
        }
        
        .metric-value {
            font-size: 28px;
            font-weight: bold;
            color: #2c3e50;
            margin-bottom: 5px;
        }
        
        .metric-change {
            font-size: 11px;
            font-weight: bold;
        }
        
        .metric-change.positive {
            color: #27ae60;
        }
        
        /* Highlight Box */
        .highlight-box {
            background: #e8f4fd;
            border-left: 4px solid #3498db;
            padding: 15px;
            margin: 20px 0;
            border-radius: 0 4px 4px 0;
        }
        
        /* Comparison Chart */
        .comparison-chart {
            text-align: center;
            margin: 25px 0;
        }
        
        .chart-bar {
            display: flex;
            justify-content: center;
            align-items: flex-end;
            gap: 30px;
            height: 100px;
            margin-bottom: 10px;
        }
        
        .bar-2023, .bar-2024 {
            width: 80px;
            background: #95a5a6;
            color: white;
            display: flex;
            align-items: flex-end;
            justify-content: center;
            padding-bottom: 10px;
            font-size: 10px;
            font-weight: bold;
        }
        
        .bar-2024 {
            background: #3498db;
        }
        
        .chart-caption {
            font-weight: bold;
            color: #27ae60;
        }
        
        /* Lists */
        ul, ol {
            margin: 15px 0;
            padding-left: 25px;
        }
        
        li {
            margin-bottom: 8px;
        }
        
        /* Paragraphs */
        p {
            margin: 12px 0;
            text-align: justify;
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
    pdf_renderer::render_layout_to_pdf(&layout_tree, &computed_styles, "multi_page_example.pdf")?;
    
    println!("Multi-page PDF generated successfully: multi_page_example.pdf");
    println!("Features demonstrated:");
    println!("- Multi-page document structure");
    println!("- Fixed headers and footers on every page");
    println!("- Page break controls (before, after, avoid)");
    println!("- Table of contents with page numbers");
    println!("- Professional document formatting");
    println!("- Cover page design");
    println!("- Complex tables and charts");
    println!("- Grid layouts for metrics");
    Ok(())
}