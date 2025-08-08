//! Advanced text styling example using the new Document API
//! Author: @bezaleel22
//! Created: 2024-12-24
//! Updated: 2025-01-06 - Migrated to use new DocumentBuilder API

use webpdf::{DocumentBuilder, WebPdfResult};
use std::fs;

fn main() -> WebPdfResult<()> {
    println!("🎨 Advanced Text Styling Example");
    println!("Testing DocumentBuilder with advanced CSS typography features\n");

    // Define comprehensive HTML with advanced text styling
    let html = r#"
        <!DOCTYPE html>
        <html>
        <head>
            <title>Advanced Text Styling</title>
            <style>
                @import url('https://fonts.googleapis.com/css2?family=Inter:wght@300;400;600;700&family=Fira+Code:wght@400;500&display=swap');
                
                body {
                    font-family: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
                    line-height: 1.6;
                    margin: 0;
                    padding: 40px;
                    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
                    min-height: 100vh;
                    color: #333;
                }
                
                .container {
                    max-width: 800px;
                    margin: 0 auto;
                    background: white;
                    padding: 60px;
                    border-radius: 20px;
                    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.1);
                }
                
                .hero-title {
                    font-size: 3.5rem;
                    font-weight: 700;
                    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
                    -webkit-background-clip: text;
                    -webkit-text-fill-color: transparent;
                    background-clip: text;
                    text-align: center;
                    margin-bottom: 1rem;
                    letter-spacing: -0.02em;
                }
                
                .subtitle {
                    font-size: 1.25rem;
                    color: #666;
                    text-align: center;
                    margin-bottom: 3rem;
                    font-weight: 300;
                }
                
                .section {
                    margin: 2.5rem 0;
                    padding: 2rem;
                    border-left: 4px solid #667eea;
                    background: #f8faff;
                    border-radius: 0 12px 12px 0;
                }
                
                .section-title {
                    font-size: 1.8rem;
                    font-weight: 600;
                    color: #2d3748;
                    margin-bottom: 1rem;
                    text-transform: uppercase;
                    letter-spacing: 0.05em;
                }
                
                .typography-demo {
                    display: grid;
                    gap: 1.5rem;
                    margin: 1.5rem 0;
                }
                
                .font-weight-demo {
                    display: flex;
                    flex-wrap: wrap;
                    gap: 1rem;
                    margin: 1rem 0;
                }
                
                .weight-300 { font-weight: 300; }
                .weight-400 { font-weight: 400; }
                .weight-600 { font-weight: 600; }
                .weight-700 { font-weight: 700; }
                
                .font-size-demo span {
                    display: block;
                    margin: 0.5rem 0;
                }
                
                .fs-small { font-size: 0.875rem; }
                .fs-normal { font-size: 1rem; }
                .fs-large { font-size: 1.25rem; }
                .fs-xl { font-size: 1.5rem; }
                .fs-2xl { font-size: 2rem; }
                
                .text-styles {
                    margin: 1.5rem 0;
                }
                
                .italic { font-style: italic; }
                .underline { text-decoration: underline; }
                .strike { text-decoration: line-through; }
                .uppercase { text-transform: uppercase; }
                .lowercase { text-transform: lowercase; }
                .capitalize { text-transform: capitalize; }
                
                .letter-spacing-demo {
                    margin: 1rem 0;
                }
                
                .ls-tight { letter-spacing: -0.05em; }
                .ls-normal { letter-spacing: 0; }
                .ls-wide { letter-spacing: 0.1em; }
                .ls-wider { letter-spacing: 0.2em; }
                
                .line-height-demo {
                    margin: 1rem 0;
                    padding: 1rem;
                    background: #f0f4f8;
                    border-radius: 8px;
                }
                
                .lh-tight { line-height: 1.2; }
                .lh-normal { line-height: 1.6; }
                .lh-loose { line-height: 2.0; }
                
                .color-demo {
                    display: grid;
                    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
                    gap: 1rem;
                    margin: 1.5rem 0;
                }
                
                .color-sample {
                    padding: 1rem;
                    border-radius: 8px;
                    text-align: center;
                    font-weight: 500;
                }
                
                .text-primary { color: #667eea; background: #eef2ff; }
                .text-secondary { color: #764ba2; background: #f3f0ff; }
                .text-success { color: #10b981; background: #ecfdf5; }
                .text-warning { color: #f59e0b; background: #fffbeb; }
                .text-danger { color: #ef4444; background: #fef2f2; }
                
                .code-block {
                    font-family: 'Fira Code', 'SF Mono', Monaco, 'Cascadia Code', 'Roboto Mono', Consolas, 'Courier New', monospace;
                    background: #1a202c;
                    color: #e2e8f0;
                    padding: 1.5rem;
                    border-radius: 12px;
                    margin: 1.5rem 0;
                    overflow-x: auto;
                    font-size: 0.9rem;
                    line-height: 1.5;
                }
                
                .code-comment { color: #718096; }
                .code-keyword { color: #ed8936; }
                .code-string { color: #68d391; }
                .code-function { color: #63b3ed; }
                
                .gradient-text {
                    background: linear-gradient(45deg, #667eea, #764ba2, #f093fb);
                    -webkit-background-clip: text;
                    -webkit-text-fill-color: transparent;
                    background-clip: text;
                    font-size: 2rem;
                    font-weight: 700;
                    text-align: center;
                    margin: 2rem 0;
                }
                
                .text-shadow-demo {
                    text-shadow: 2px 2px 4px rgba(0, 0, 0, 0.3);
                    font-size: 1.5rem;
                    font-weight: 600;
                    color: #2d3748;
                    text-align: center;
                    margin: 1.5rem 0;
                }
                
                .quote {
                    font-size: 1.25rem;
                    font-style: italic;
                    color: #4a5568;
                    border-left: 4px solid #e2e8f0;
                    padding-left: 1.5rem;
                    margin: 2rem 0;
                    position: relative;
                }
                
                .quote::before {
                    content: '"';
                    font-size: 4rem;
                    color: #e2e8f0;
                    position: absolute;
                    left: -0.5rem;
                    top: -1rem;
                    font-family: Georgia, serif;
                }
                
                .stats-grid {
                    display: grid;
                    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
                    gap: 1.5rem;
                    margin: 2rem 0;
                }
                
                .stat-card {
                    text-align: center;
                    padding: 1.5rem;
                    background: white;
                    border-radius: 12px;
                    box-shadow: 0 4px 6px rgba(0, 0, 0, 0.1);
                    border-top: 4px solid #667eea;
                }
                
                .stat-number {
                    font-size: 2.5rem;
                    font-weight: 700;
                    color: #667eea;
                    display: block;
                }
                
                .stat-label {
                    font-size: 0.875rem;
                    color: #718096;
                    text-transform: uppercase;
                    letter-spacing: 0.05em;
                    margin-top: 0.5rem;
                }
            </style>
        </head>
        <body>
            <div class="container">
                <h1 class="hero-title">Typography Showcase</h1>
                <p class="subtitle">Demonstrating advanced text styling capabilities with WebPDF</p>
                
                <div class="section">
                    <h2 class="section-title">Font Weights</h2>
                    <div class="font-weight-demo">
                        <span class="weight-300">Light Weight (300)</span>
                        <span class="weight-400">Normal Weight (400)</span>
                        <span class="weight-600">Semi-Bold Weight (600)</span>
                        <span class="weight-700">Bold Weight (700)</span>
                    </div>
                </div>
                
                <div class="section">
                    <h2 class="section-title">Font Sizes</h2>
                    <div class="font-size-demo">
                        <span class="fs-small">Small Text (0.875rem)</span>
                        <span class="fs-normal">Normal Text (1rem)</span>
                        <span class="fs-large">Large Text (1.25rem)</span>
                        <span class="fs-xl">Extra Large (1.5rem)</span>
                        <span class="fs-2xl">2X Large (2rem)</span>
                    </div>
                </div>
                
                <div class="section">
                    <h2 class="section-title">Text Decorations</h2>
                    <div class="text-styles">
                        <p class="italic">Italic text styling</p>
                        <p class="underline">Underlined text</p>
                        <p class="strike">Strikethrough text</p>
                        <p class="uppercase">uppercase text transformation</p>
                        <p class="lowercase">LOWERCASE TEXT TRANSFORMATION</p>
                        <p class="capitalize">capitalize text transformation</p>
                    </div>
                </div>
                
                <div class="section">
                    <h2 class="section-title">Letter Spacing</h2>
                    <div class="letter-spacing-demo">
                        <p class="ls-tight">Tight letter spacing</p>
                        <p class="ls-normal">Normal letter spacing</p>
                        <p class="ls-wide">Wide letter spacing</p>
                        <p class="ls-wider">Wider letter spacing</p>
                    </div>
                </div>
                
                <div class="section">
                    <h2 class="section-title">Line Heights</h2>
                    <div class="line-height-demo">
                        <p class="lh-tight">This paragraph demonstrates tight line height. Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.</p>
                        <p class="lh-normal">This paragraph demonstrates normal line height. Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.</p>
                        <p class="lh-loose">This paragraph demonstrates loose line height. Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.</p>
                    </div>
                </div>
                
                <div class="section">
                    <h2 class="section-title">Color Variations</h2>
                    <div class="color-demo">
                        <div class="color-sample text-primary">Primary Color</div>
                        <div class="color-sample text-secondary">Secondary Color</div>
                        <div class="color-sample text-success">Success Color</div>
                        <div class="color-sample text-warning">Warning Color</div>
                        <div class="color-sample text-danger">Danger Color</div>
                    </div>
                </div>
                
                <div class="section">
                    <h2 class="section-title">Code Typography</h2>
                    <div class="code-block">
<span class="code-comment">// Advanced text rendering example</span>
<span class="code-keyword">use</span> webpdf::{<span class="code-function">DocumentBuilder</span>, <span class="code-function">WebPdfResult</span>};

<span class="code-keyword">fn</span> <span class="code-function">main</span>() -> <span class="code-function">WebPdfResult</span>&lt;()&gt; {
    <span class="code-keyword">let</span> pdf = <span class="code-function">DocumentBuilder</span>::new()
        .html(<span class="code-string">"&lt;h1&gt;Hello, PDF!&lt;/h1&gt;"</span>)
        .build()?;
    
    std::fs::write(<span class="code-string">"output.pdf"</span>, pdf)?;
    <span class="code-function">Ok</span>(())
}
                    </div>
                </div>
                
                <div class="gradient-text">Gradient Text Effect</div>
                <div class="text-shadow-demo">Text with Shadow</div>
                
                <blockquote class="quote">
                    Typography is the craft of endowing human language with a durable visual form.
                </blockquote>
                
                <div class="section">
                    <h2 class="section-title">Performance Statistics</h2>
                    <div class="stats-grid">
                        <div class="stat-card">
                            <span class="stat-number">2.5x</span>
                            <span class="stat-label">Faster Rendering</span>
                        </div>
                        <div class="stat-card">
                            <span class="stat-number">95%</span>
                            <span class="stat-label">CSS Support</span>
                        </div>
                        <div class="stat-card">
                            <span class="stat-number">100+</span>
                            <span class="stat-label">Font Families</span>
                        </div>
                        <div class="stat-card">
                            <span class="stat-number">∞</span>
                            <span class="stat-label">Possibilities</span>
                        </div>
                    </div>
                </div>
            </div>
        </body>
        </html>
    "#;

    // Create styled PDF using DocumentBuilder
    println!("Creating styled PDF with DocumentBuilder...");
    let pdf_bytes = DocumentBuilder::new()
        .html(html)
        .font_family("Inter")
        .font_size(16.0)
        .dpi(150.0)
        .build()?;

    // Save the main document
    fs::write("styled_text.pdf", &pdf_bytes)?;
    println!("✓ Created styled_text.pdf ({} bytes)", pdf_bytes.len());

    // Create a typography comparison document
    let comparison_html = r#"
        <!DOCTYPE html>
        <html>
        <head>
            <title>Typography Comparison</title>
            <style>
                body {
                    font-family: Arial, sans-serif;
                    line-height: 1.6;
                    margin: 40px;
                    max-width: 800px;
                }
                
                .comparison-grid {
                    display: grid;
                    grid-template-columns: 1fr 1fr;
                    gap: 2rem;
                    margin: 2rem 0;
                }
                
                .font-example {
                    padding: 1.5rem;
                    border: 2px solid #e2e8f0;
                    border-radius: 8px;
                    background: #f8fafc;
                }
                
                .font-title {
                    font-size: 1.25rem;
                    font-weight: 600;
                    margin-bottom: 1rem;
                    color: #2d3748;
                    border-bottom: 2px solid #4299e1;
                    padding-bottom: 0.5rem;
                }
                
                .serif-font { font-family: Georgia, 'Times New Roman', serif; }
                .sans-serif-font { font-family: Arial, Helvetica, sans-serif; }
                .monospace-font { font-family: 'Courier New', Consolas, monospace; }
                .custom-font { font-family: 'Inter', system-ui, sans-serif; }
                
                .size-demo {
                    margin: 1rem 0;
                }
                
                .weight-demo {
                    margin: 0.5rem 0;
                }
                
                h1 { color: #1a365d; margin-bottom: 2rem; text-align: center; }
                h2 { color: #2c5282; margin-top: 2rem; }
                
                .highlight {
                    background: linear-gradient(120deg, #a8edea 0%, #fed6e3 100%);
                    padding: 0.2em 0.4em;
                    border-radius: 4px;
                }
            </style>
        </head>
        <body>
            <h1>Font Family Comparison</h1>
            
            <div class="comparison-grid">
                <div class="font-example serif-font">
                    <div class="font-title">Serif Font (Georgia)</div>
                    <p>The quick brown fox jumps over the lazy dog.</p>
                    <div class="size-demo">
                        <div style="font-size: 12px;">12px: Small serif text</div>
                        <div style="font-size: 16px;">16px: Normal serif text</div>
                        <div style="font-size: 20px;">20px: Large serif text</div>
                    </div>
                    <div class="weight-demo">
                        <div style="font-weight: 400;">Normal weight</div>
                        <div style="font-weight: 700;">Bold weight</div>
                    </div>
                </div>
                
                <div class="font-example sans-serif-font">
                    <div class="font-title">Sans-Serif Font (Arial)</div>
                    <p>The quick brown fox jumps over the lazy dog.</p>
                    <div class="size-demo">
                        <div style="font-size: 12px;">12px: Small sans-serif text</div>
                        <div style="font-size: 16px;">16px: Normal sans-serif text</div>
                        <div style="font-size: 20px;">20px: Large sans-serif text</div>
                    </div>
                    <div class="weight-demo">
                        <div style="font-weight: 400;">Normal weight</div>
                        <div style="font-weight: 700;">Bold weight</div>
                    </div>
                </div>
                
                <div class="font-example monospace-font">
                    <div class="font-title">Monospace Font (Courier)</div>
                    <p>The quick brown fox jumps over the lazy dog.</p>
                    <div class="size-demo">
                        <div style="font-size: 12px;">12px: Small monospace text</div>
                        <div style="font-size: 16px;">16px: Normal monospace text</div>
                        <div style="font-size: 20px;">20px: Large monospace text</div>
                    </div>
                    <div class="weight-demo">
                        <div style="font-weight: 400;">Normal weight</div>
                        <div style="font-weight: 700;">Bold weight</div>
                    </div>
                </div>
                
                <div class="font-example custom-font">
                    <div class="font-title">Modern Font (Inter)</div>
                    <p>The quick brown fox jumps over the lazy dog.</p>
                    <div class="size-demo">
                        <div style="font-size: 12px;">12px: Small modern text</div>
                        <div style="font-size: 16px;">16px: Normal modern text</div>
                        <div style="font-size: 20px;">20px: Large modern text</div>
                    </div>
                    <div class="weight-demo">
                        <div style="font-weight: 400;">Normal weight</div>
                        <div style="font-weight: 700;">Bold weight</div>
                    </div>
                </div>
            </div>
            
            <h2>Text Feature Demonstration</h2>
            <p>This document showcases <span class="highlight">advanced typography features</span> available in WebPDF:</p>
            <ul>
                <li><strong>Multiple font families</strong> with proper fallbacks</li>
                <li><em>Text styling</em> including italic and bold variations</li>
                <li><u>Text decorations</u> like underlines and strikethrough</li>
                <li>Precise <span style="letter-spacing: 0.2em;">letter spacing</span> control</li>
                <li>Line height adjustments for optimal readability</li>
                <li>Color variations and gradient effects</li>
            </ul>
            
            <h2>Code Sample</h2>
            <div style="background: #2d3748; color: #e2e8f0; padding: 1rem; border-radius: 8px; font-family: monospace;">
                // Example: Creating a styled PDF<br>
                let pdf = DocumentBuilder::new()<br>
                &nbsp;&nbsp;&nbsp;&nbsp;.html(html_content)<br>
                &nbsp;&nbsp;&nbsp;&nbsp;.font_family("Inter")<br>
                &nbsp;&nbsp;&nbsp;&nbsp;.font_size(16.0)<br>
                &nbsp;&nbsp;&nbsp;&nbsp;.build()?;
            </div>
        </body>
        </html>
    "#;

    let comparison_pdf = DocumentBuilder::new()
        .html(comparison_html)
        .font_family("Arial")
        .build()?;

    fs::write("typography_comparison.pdf", &comparison_pdf)?;
    println!("✓ Created typography_comparison.pdf ({} bytes)", comparison_pdf.len());

    println!("\n🎉 Advanced text styling examples completed!");
    println!("Generated files:");
    println!("  - styled_text.pdf (comprehensive typography showcase)");
    println!("  - typography_comparison.pdf (font family comparison)");

    println!("\n📊 Example demonstrates:");
    println!("  ✓ Advanced CSS typography features");
    println!("  ✓ Multiple font families and weights");
    println!("  ✓ Text decorations and transformations");
    println!("  ✓ Letter spacing and line height control");
    println!("  ✓ Color variations and gradients");
    println!("  ✓ Code syntax highlighting");
    println!("  ✓ Modern layout techniques (Grid, Flexbox)");
    println!("  ✓ Responsive design patterns");

    Ok(())
}
