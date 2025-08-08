//! CSS Grid and Flexbox layouts example
//! Author: @bezaleel22
//! Created: 2024-12-24

use webpdf::prototype::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== CSS Grid and Flexbox Layouts Example ===");
    
    let html = r#"
        <div class="document">
            <h1>CSS Layout Systems</h1>
            
            <!-- Flexbox Examples -->
            <section class="flexbox-section">
                <h2>Flexbox Layouts</h2>
                
                <h3>Basic Flex Container</h3>
                <div class="flex-container basic">
                    <div class="flex-item">Item 1</div>
                    <div class="flex-item">Item 2</div>
                    <div class="flex-item">Item 3</div>
                </div>
                
                <h3>Justify Content Variations</h3>
                <div class="flex-demo">
                    <h4>Space Between</h4>
                    <div class="flex-container space-between">
                        <div class="flex-item small">A</div>
                        <div class="flex-item small">B</div>
                        <div class="flex-item small">C</div>
                    </div>
                    
                    <h4>Space Around</h4>
                    <div class="flex-container space-around">
                        <div class="flex-item small">A</div>
                        <div class="flex-item small">B</div>
                        <div class="flex-item small">C</div>
                    </div>
                    
                    <h4>Center</h4>
                    <div class="flex-container center">
                        <div class="flex-item small">A</div>
                        <div class="flex-item small">B</div>
                        <div class="flex-item small">C</div>
                    </div>
                </div>
                
                <h3>Flex Direction</h3>
                <div class="flex-direction-demo">
                    <div class="flex-container column">
                        <div class="flex-item">Vertical 1</div>
                        <div class="flex-item">Vertical 2</div>
                        <div class="flex-item">Vertical 3</div>
                    </div>
                </div>
                
                <h3>Flex Properties</h3>
                <div class="flex-container flex-props">
                    <div class="flex-item flex-1">Flex: 1</div>
                    <div class="flex-item flex-2">Flex: 2</div>
                    <div class="flex-item flex-1">Flex: 1</div>
                </div>
            </section>
            
            <!-- CSS Grid Examples -->
            <section class="grid-section">
                <h2>CSS Grid Layouts</h2>
                
                <h3>Basic Grid</h3>
                <div class="grid-container basic-grid">
                    <div class="grid-item">1</div>
                    <div class="grid-item">2</div>
                    <div class="grid-item">3</div>
                    <div class="grid-item">4</div>
                    <div class="grid-item">5</div>
                    <div class="grid-item">6</div>
                </div>
                
                <h3>Named Grid Areas</h3>
                <div class="grid-container named-areas">
                    <div class="grid-item header">Header</div>
                    <div class="grid-item sidebar">Sidebar</div>
                    <div class="grid-item main">Main Content</div>
                    <div class="grid-item footer">Footer</div>
                </div>
                
                <h3>Grid with Spanning</h3>
                <div class="grid-container spanning-grid">
                    <div class="grid-item span-2">Spans 2 columns</div>
                    <div class="grid-item">Regular</div>
                    <div class="grid-item">Regular</div>
                    <div class="grid-item span-row">Spans 2 rows</div>
                    <div class="grid-item">Regular</div>
                </div>
            </section>
            
            <!-- Complex Layout Example -->
            <section class="complex-section">
                <h2>Complex Layout Example</h2>
                <div class="page-layout">
                    <header class="page-header">
                        <h3>Website Header</h3>
                        <nav class="main-nav">
                            <div class="nav-item">Home</div>
                            <div class="nav-item">About</div>
                            <div class="nav-item">Services</div>
                            <div class="nav-item">Contact</div>
                        </nav>
                    </header>
                    
                    <main class="page-main">
                        <aside class="sidebar">
                            <h4>Sidebar</h4>
                            <div class="sidebar-item">Link 1</div>
                            <div class="sidebar-item">Link 2</div>
                            <div class="sidebar-item">Link 3</div>
                        </aside>
                        
                        <article class="content">
                            <h4>Main Content</h4>
                            <p>This is a complex layout combining CSS Grid for the overall page structure and Flexbox for component-level arrangements.</p>
                            
                            <div class="content-cards">
                                <div class="card">
                                    <h5>Card 1</h5>
                                    <p>Some content here</p>
                                </div>
                                <div class="card">
                                    <h5>Card 2</h5>
                                    <p>More content here</p>
                                </div>
                                <div class="card">
                                    <h5>Card 3</h5>
                                    <p>Even more content</p>
                                </div>
                            </div>
                        </article>
                    </main>
                    
                    <footer class="page-footer">
                        <p>© 2024 Layout Example</p>
                    </footer>
                </div>
            </section>
        </div>
    "#;
    
    let css = r#"
        .document {
            font-family: Arial, sans-serif;
            padding: 20px;
            max-width: 1000px;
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
            font-size: 24px;
            margin-top: 40px;
            margin-bottom: 20px;
            border-bottom: 2px solid #bdc3c7;
            padding-bottom: 10px;
        }
        
        h3 {
            color: #34495e;
            font-size: 18px;
            margin-top: 25px;
            margin-bottom: 15px;
        }
        
        h4 {
            color: #34495e;
            font-size: 16px;
            margin-top: 20px;
            margin-bottom: 10px;
        }
        
        h5 {
            color: #34495e;
            font-size: 14px;
            margin-top: 15px;
            margin-bottom: 8px;
        }
        
        section {
            margin-bottom: 40px;
            padding: 20px;
            border: 1px solid #ecf0f1;
            border-radius: 8px;
            background: #f8f9fa;
        }
        
        /* Flexbox Styles */
        .flex-container {
            display: flex;
            border: 2px solid #3498db;
            background: white;
            padding: 10px;
            margin: 15px 0;
            min-height: 60px;
        }
        
        .flex-container.basic {
            justify-content: flex-start;
        }
        
        .flex-container.space-between {
            justify-content: space-between;
        }
        
        .flex-container.space-around {
            justify-content: space-around;
        }
        
        .flex-container.center {
            justify-content: center;
        }
        
        .flex-container.column {
            flex-direction: column;
            height: 200px;
        }
        
        .flex-container.flex-props {
            height: 80px;
        }
        
        .flex-item {
            background: #e74c3c;
            color: white;
            padding: 15px;
            margin: 5px;
            text-align: center;
            font-weight: bold;
            border-radius: 4px;
            min-width: 80px;
        }
        
        .flex-item.small {
            min-width: 40px;
            padding: 10px;
        }
        
        .flex-item.flex-1 {
            flex: 1;
        }
        
        .flex-item.flex-2 {
            flex: 2;
            background: #2ecc71;
        }
        
        /* CSS Grid Styles */
        .grid-container {
            display: grid;
            gap: 10px;
            border: 2px solid #9b59b6;
            background: white;
            padding: 15px;
            margin: 15px 0;
        }
        
        .basic-grid {
            grid-template-columns: repeat(3, 1fr);
            grid-template-rows: repeat(2, 100px);
        }
        
        .named-areas {
            grid-template-columns: 200px 1fr;
            grid-template-rows: 60px 1fr 60px;
            grid-template-areas:
                "header header"
                "sidebar main"
                "footer footer";
            height: 300px;
        }
        
        .spanning-grid {
            grid-template-columns: repeat(3, 1fr);
            grid-template-rows: repeat(3, 80px);
        }
        
        .grid-item {
            background: #f39c12;
            color: white;
            padding: 15px;
            text-align: center;
            font-weight: bold;
            border-radius: 4px;
            display: flex;
            align-items: center;
            justify-content: center;
        }
        
        .grid-item.header {
            grid-area: header;
            background: #2c3e50;
        }
        
        .grid-item.sidebar {
            grid-area: sidebar;
            background: #34495e;
        }
        
        .grid-item.main {
            grid-area: main;
            background: #3498db;
        }
        
        .grid-item.footer {
            grid-area: footer;
            background: #2c3e50;
        }
        
        .grid-item.span-2 {
            grid-column: span 2;
            background: #e67e22;
        }
        
        .grid-item.span-row {
            grid-row: span 2;
            background: #1abc9c;
        }
        
        /* Complex Layout */
        .page-layout {
            display: grid;
            grid-template-columns: 1fr;
            grid-template-rows: auto 1fr auto;
            min-height: 500px;
            border: 2px solid #2c3e50;
            background: white;
        }
        
        .page-header {
            background: #2c3e50;
            color: white;
            padding: 20px;
            display: flex;
            justify-content: space-between;
            align-items: center;
        }
        
        .page-header h3 {
            margin: 0;
            color: white;
        }
        
        .main-nav {
            display: flex;
            gap: 20px;
        }
        
        .nav-item {
            padding: 8px 16px;
            background: #34495e;
            border-radius: 4px;
            cursor: pointer;
        }
        
        .page-main {
            display: grid;
            grid-template-columns: 200px 1fr;
            gap: 0;
        }
        
        .sidebar {
            background: #ecf0f1;
            padding: 20px;
            border-right: 1px solid #bdc3c7;
        }
        
        .sidebar h4 {
            margin-top: 0;
            color: #2c3e50;
        }
        
        .sidebar-item {
            padding: 8px 12px;
            margin: 5px 0;
            background: #d5dbdb;
            border-radius: 4px;
            cursor: pointer;
        }
        
        .content {
            padding: 20px;
        }
        
        .content h4 {
            margin-top: 0;
            color: #2c3e50;
        }
        
        .content-cards {
            display: flex;
            gap: 15px;
            margin-top: 20px;
        }
        
        .card {
            flex: 1;
            background: #f8f9fa;
            border: 1px solid #dee2e6;
            border-radius: 8px;
            padding: 15px;
        }
        
        .card h5 {
            margin-top: 0;
            color: #2c3e50;
        }
        
        .card p {
            margin-bottom: 0;
            color: #666;
            font-size: 14px;
        }
        
        .page-footer {
            background: #34495e;
            color: white;
            padding: 15px 20px;
            text-align: center;
        }
        
        .page-footer p {
            margin: 0;
            font-size: 14px;
        }
        
        /* General paragraph styling */
        p {
            color: #2c3e50;
            margin: 10px 0;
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
    let output_path = "layouts_example.pdf";
    pdf_renderer::render_layout_to_pdf(&layout_tree, &computed_styles, output_path)?;
    
    println!("Layouts PDF generated successfully: {}", output_path);
    println!("Features demonstrated:");
    println!("- Flexbox layouts with various justify-content options");
    println!("- Flex direction (row and column)");
    println!("- Flex grow/shrink properties");
    println!("- CSS Grid with explicit columns and rows");
    println!("- Named grid areas for semantic layouts");
    println!("- Grid item spanning across columns and rows");
    println!("- Complex page layout combining Grid and Flexbox");
    println!("- Responsive design patterns");
    Ok(())
}