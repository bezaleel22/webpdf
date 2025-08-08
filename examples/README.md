# WebPDF Examples

This directory contains comprehensive examples demonstrating the features of the WebPDF library for converting HTML/CSS to PDF documents.

## Overview

WebPDF is a Rust library that implements a complete HTML-to-PDF rendering pipeline, including:
- **HTML parsing** with html5ever → DOM tree construction
- **CSS parsing** with cssparser → Style rules with specificity calculation
- **Style cascade** → Computed styles per element with inheritance
- **Layout engine** powered by Taffy → Positioned elements with text measurement
- **PDF generation** using Krilla → High-quality PDF output

## Quick Start

To run any example:

```bash
cargo run --example <example_name>
```

**Try these first:**
```bash
# Complete pipeline demonstration
cargo run --example basic_usage

# Simple document creation
cargo run --example 01_basic_document

# Advanced typography
cargo run --example 10_fonts

# Modern CSS layouts
cargo run --example 11_layouts

# Multi-page documents
cargo run --example 13_multi_page
```

## Available Examples

### Core Examples

#### `basic_usage.rs` - Complete HTML→PDF Pipeline
**Status: ✅ Working**
- Demonstrates the complete browser rendering pipeline
- HTML parsing → DOM tree
- CSS parsing → Style rules with specificity
- Style cascade → Computed styles per element
- Layout → Taffy tree with positioned elements
- PDF generation

**Features:**
- DOM tree construction
- CSS specificity calculation
- Style cascading and inheritance
- Layout computation
- Text measurement
- PDF output

#### `01_basic_document.rs` - Simple Document Creation
**Status: ✅ Fixed**
- Basic PDF document with styled text
- Simple HTML structure with CSS styling
- Demonstrates fundamental document creation

**Features:**
- Basic HTML elements (div, h1, p)
- CSS styling (colors, fonts, spacing)
- Document metadata handling

#### `02_styled_text.rs` - Advanced Text Styling
**Status: ✅ Fixed**
- Advanced typography and text effects
- Multiple font styles and decorations
- Text layout demonstrations

**Features:**
- Font families and sizes
- Text effects (shadows, gradients, outlines)
- Multi-column layouts
- Advanced typography
- CSS text styling properties

#### `03_tables.rs` - Table Creation and Styling
**Status: ✅ Fixed**
- Complex table layouts with styling
- Headers, footers, and data rows
- Table-specific CSS properties

**Features:**
- Table structure (thead, tbody, tfoot)
- Cell styling and alignment
- Row striping and hover effects
- Border and spacing control

#### `04_images.rs` - Image Handling
**Status: ✅ Fixed**
- Image embedding in PDF documents
- Various image sources and formats
- Image sizing and positioning

**Features:**
- Local image files
- Base64 embedded images
- Remote image URLs (placeholder)
- Image styling (borders, shadows, sizing)

### Layout and Positioning

#### `05_svg.rs` - SVG Graphics
**Status: ✅ Created**
- SVG graphics rendering in PDFs
- Vector graphics support
- CSS-based graphics as SVG placeholders

**Features:**
- SVG element embedding
- CSS-styled graphics
- Vector graphics positioning

#### `07_print_media.rs` - Print Media Queries
**Status: ✅ Created**
- CSS @media print queries
- Print-specific styling
- Page break controls

**Features:**
- @media print vs @media screen
- Fixed headers and footers
- Page break controls (before, after, avoid)
- Print-optimized layouts

#### `09_positioning.rs` - CSS Positioning
**Status: ✅ Created**
- CSS positioning systems
- Static, relative, absolute, fixed, sticky positioning
- Z-index layering

**Features:**
- Position property demonstrations
- Offset properties (top, right, bottom, left)
- Z-index stacking contexts
- Position combinations

#### `10_fonts.rs` - Typography and Fonts
**Status: ✅ Created**
- Font families, weights, and styles
- Text decorations and transformations
- Spacing and line height

**Features:**
- System font families (serif, sans-serif, monospace)
- Font weights (300-800)
- Font styles (normal, italic, oblique)
- Text decorations (underline, overline, strikethrough)
- Text transformations (uppercase, lowercase, capitalize)
- Letter and word spacing
- Line height variations

#### `11_layouts.rs` - CSS Grid and Flexbox
**Status: ✅ Created**
- Modern CSS layout systems
- Flexbox and CSS Grid demonstrations
- Complex page layouts

**Features:**
- Flexbox containers and items
- Justify-content and align-items
- Flex direction and wrap
- CSS Grid template areas
- Grid item spanning
- Complex layout combinations

### Advanced Features

#### `13_multi_page.rs` - Multi-page Documents
**Status: ✅ Created**
- Professional multi-page document structure
- Headers, footers, and pagination
- Page break controls

**Features:**
- Fixed headers and footers on every page
- Table of contents with page numbers
- Page break controls (page-break-before, page-break-after, page-break-inside)
- Professional document formatting
- Cover page design
- Complex tables and metrics

#### `06_forms.rs` - Interactive Charts (Placeholder)
**Status: ✅ Fixed**
- Interactive chart demonstrations
- Data visualization in PDFs
- Chart tooltips and interactions (placeholder)

**Features:**
- Chart data structure
- Interactive elements (placeholder)
- Chart styling and layout

#### `08_charts.rs` - Chart Generation
**Status: ✅ Fixed**
- Chart and data visualization
- Multiple chart types
- Chart styling and customization

**Features:**
- Bar charts, line charts, pie charts
- Chart data formatting
- Chart styling and colors
- Data visualization layouts

## Example Output

Each example generates a PDF file in the project root directory:

| Example | Output PDF | Description |
|---------|------------|-------------|
| `basic_usage.rs` | `output.pdf` | Complete HTML→PDF pipeline demo |
| `01_basic_document.rs` | `basic_document.pdf` | Simple styled document |
| `02_styled_text.rs` | `styled_text.pdf` | Advanced typography showcase |
| `03_tables.rs` | `tables.pdf` | Complex table layouts |
| `04_images.rs` | `images.pdf` | Image handling demo |
| `05_svg.rs` | `svg_example.pdf` | SVG graphics (CSS-based) |
| `06_forms.rs` | `interactive_charts.pdf` | Interactive charts (placeholder) |
| `07_print_media.rs` | `print_media_example.pdf` | Print media queries |
| `08_charts.rs` | `charts_example.pdf` | Chart generation |
| `09_positioning.rs` | `positioning_example.pdf` | CSS positioning systems |
| `10_fonts.rs` | `fonts_typography.pdf` | Font and typography demo |
| `11_layouts.rs` | `layouts_example.pdf` | CSS Grid and Flexbox |
| `13_multi_page.rs` | `multi_page_example.pdf` | Professional multi-page doc |

## Features Demonstrated

### HTML Features
- ✅ Basic HTML elements (div, p, h1-h6, span)
- ✅ Text formatting (strong, em, u)
- ✅ Lists (ul, ol, li)
- ✅ Tables (table, thead, tbody, tfoot, tr, td, th)
- ✅ Links (a)
- ✅ Images (img) - placeholder support
- ✅ Semantic elements (header, main, footer, section, article, aside)

### CSS Features
- ✅ Selectors (element, class, ID)
- ✅ CSS specificity calculation
- ✅ Font properties (family, size, weight, style)
- ✅ Text properties (color, decoration, transform, spacing)
- ✅ Box model (margin, padding, border)
- ✅ Background properties
- ✅ Positioning (static, relative, absolute, fixed, sticky)
- ✅ Flexbox layout
- ✅ CSS Grid layout
- ✅ Media queries (@media print)
- ✅ Page break controls

### PDF Features
- ✅ Multi-page documents
- ✅ Page headers and footers
- ✅ Page numbering
- ✅ Print-optimized layouts
- ✅ Vector graphics support (CSS-based)
- ✅ Text measurement and layout
- ✅ Professional document formatting

## Development Notes

### Current Implementation Status
- **HTML Parsing**: Complete (html5ever)
- **CSS Parsing**: Basic implementation with specificity
- **Style Cascade**: Basic inheritance and specificity
- **Layout Engine**: Taffy integration with text measurement
- **PDF Rendering**: Krilla-based output

### Limitations
- SVG rendering is placeholder (CSS-based graphics)
- Image loading from external sources not implemented
- Advanced CSS features may have limited support
- Interactive PDF features are placeholders

### Roadmap & Future Enhancements
- **Phase 1**: Full SVG parsing and rendering with krilla-svg
- **Phase 2**: External image loading and processing
- **Phase 3**: Advanced CSS features (animations, transforms, filters)
- **Phase 4**: Interactive PDF elements and form fields
- **Phase 5**: Custom font loading and web fonts
- **Phase 6**: Performance optimizations and streaming

## Contributing

To add new examples:
1. Create a new `.rs` file in the `examples/` directory
2. Follow the existing pattern:
   ```rust
   use webpdf::prototype::*;
   
   fn main() -> Result<(), Box<dyn std::error::Error>> {
       // HTML and CSS content
       let html = r#"..."#;
       let css = r#"..."#;
       
       // Parse and render
       let dom = dom_parser::parse_html_from_string(&html);
       let css_rules = css_parser::parse_css_with_specificity(css);
       let computed_styles = style_cascade::compute_styles_for_elements(&dom.document, &css_rules);
       let layout_tree = taffy_layout::build_taffy_tree(&dom.document, &computed_styles);
       
       pdf_renderer::render_layout_to_pdf(&layout_tree, &computed_styles, "output.pdf")?;
       Ok(())
   }
   ```
3. Update this README with the new example
4. Test that the example compiles and runs successfully

## Testing Examples

### Quick Test Suite
```bash
# Test that all examples compile
cargo check --example basic_usage
cargo check --example 01_basic_document
cargo check --example 02_styled_text
cargo check --example 03_tables
cargo check --example 04_images
cargo check --example 05_svg
cargo check --example 06_forms
cargo check --example 07_print_media
cargo check --example 08_charts
cargo check --example 09_positioning
cargo check --example 10_fonts
cargo check --example 11_layouts
cargo check --example 13_multi_page
```

### Generate All PDFs
```bash
# Run all examples to generate PDFs
for example in basic_usage 01_basic_document 02_styled_text 03_tables 04_images 05_svg 06_forms 07_print_media 08_charts 09_positioning 10_fonts 11_layouts 13_multi_page; do
    echo "Running $example..."
    cargo run --example $example
done
```

### Validation
Each example should:
- ✅ Compile without errors (warnings are acceptable)
- ✅ Generate a PDF file in the project root
- ✅ PDF should open correctly in PDF viewers
- ✅ Content should match the example's intended demonstration

## Implementation Status Summary

| Feature Category | Status | Examples |
|------------------|--------|----------|
| **Core Pipeline** | ✅ Complete | `basic_usage` |
| **Basic HTML/CSS** | ✅ Working | `01_basic_document`, `02_styled_text` |
| **Tables** | ✅ Working | `03_tables` |
| **Images** | 🔄 Placeholder | `04_images` |
| **SVG Graphics** | 🔄 CSS-based | `05_svg` |
| **Typography** | ✅ Working | `10_fonts` |
| **Layout Systems** | ✅ Working | `11_layouts` |
| **Positioning** | ✅ Working | `09_positioning` |
| **Print Media** | ✅ Working | `07_print_media` |
| **Multi-page** | ✅ Working | `13_multi_page` |
| **Charts** | 🔄 Placeholder | `06_forms`, `08_charts` |

**Legend:**
- ✅ Fully implemented and working
- 🔄 Partial implementation or placeholder
- ❌ Not yet implemented