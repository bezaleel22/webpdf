//! HTML to PDF Converter - Browser Engine Pipeline
//!
//! This implements the core browser rendering pipeline:
//! 1. Parse HTML → DOM tree
//! 2. Parse CSS → Style rules with specificity
//! 3. Style cascade → Computed styles per element
//! 4. Layout → Taffy tree with positioned elements

use webpdf::prototype::*;
use taffy::prelude::*;

fn main() {
    // Step 1: Parse HTML with html5ever → build DOM node graph
    println!("=== Step 1: Parse HTML → DOM tree ===");
    let dom = dom_parser::parse_html_to_dom("sample.html");
    let document = dom.document;
    dom_parser::print_dom(&document, 0);
    
    // Step 2: Parse CSS with cssparser + selectors, build rule list
    println!("\n=== Step 2: Parse CSS → Style rules with specificity ===");
    let css_content = css_parser::extract_css_from_dom(&document);
    let mut all_rules = Vec::new();
    
    if !css_content.is_empty() {
        for (i, css) in css_content.iter().enumerate() {
            println!("Style block {}:", i + 1);
            let rules = css_parser::parse_css_with_specificity(css);
            for rule in &rules {
                println!("  Selector: '{}' (specificity: {})", rule.selector, rule.specificity);
                for (property, value) in &rule.declarations {
                    println!("    {}: {}", property, value);
                }
                println!();
            }
            all_rules.extend(rules);
        }
    } else {
        println!("No CSS styles found in the document.");
    }
    
    // Step 3: Cascade rules using specificity and inheritance → compute ComputedStyle per node
    println!("\n=== Step 3: Style cascade → Computed styles per element ===");
    let computed_styles = style_cascade::compute_styles_for_elements(&document, &all_rules);
    for computed in &computed_styles {
        println!("Element: <{}>", computed.element_name);
        if let Some(id) = &computed.element_id {
            println!("  ID: #{}", id);
        }
        if !computed.element_classes.is_empty() {
            println!("  Classes: .{}", computed.element_classes.join(", ."));
        }
        if !computed.styles.is_empty() {
            println!("  Computed styles (after cascading):");
            for (property, value) in &computed.styles {
                println!("    {}: {}", property, value);
            }
        } else {
            println!("  No matching styles");
        }
        println!();
    }
    
    // Step 4: Convert each DOM node into a taffy::Style and build a TaffyTree
    println!("\n=== Step 4: Layout → Taffy tree with positioned elements ===");
    let mut layout_tree = taffy_layout::build_taffy_tree(&document, &computed_styles);
    taffy_layout::print_taffy_tree(&layout_tree);
    
    // Step 5: Compute layout with available space
    println!("\n=== Layout Computation ===");
    let available_space = Size {
        width: AvailableSpace::Definite(800.0),
        height: AvailableSpace::MaxContent,
    };
    
    match layout_tree.taffy.compute_layout_with_measure(
        layout_tree.root_node,
        available_space,
        text_measurement::measure_function
    ) {
        Ok(_) => {
            println!("Layout computed successfully!");
            print_layout_results(&layout_tree.taffy, layout_tree.root_node, 0);
            
            // Step 6: Render to PDF
            println!("\n=== Step 6: PDF Generation ===");
            match pdf_renderer::render_layout_to_pdf(&layout_tree, &computed_styles, "output.pdf") {
                Ok(_) => println!("PDF generation completed successfully!"),
                Err(e) => println!("PDF generation failed: {:?}", e),
            }
        }
        Err(e) => {
            println!("Layout computation failed: {:?}", e);
        }
    }
}

fn print_layout_results(taffy: &TaffyTree<taffy_layout::NodeContext>, node: NodeId, indent: usize) {
    let indent_str = "  ".repeat(indent);
    let layout = taffy.layout(node).unwrap();
    let context = taffy.get_node_context(node);
    
    match context {
        Some(taffy_layout::NodeContext::Element { tag_name, .. }) => {
            println!("{}Element: <{}> - Position: ({:.1}, {:.1}) Size: {:.1}x{:.1}",
                indent_str, tag_name, layout.location.x, layout.location.y, layout.size.width, layout.size.height);
        }
        Some(taffy_layout::NodeContext::Text(text)) => {
            println!("{}Text: \"{}\" - Position: ({:.1}, {:.1}) Size: {:.1}x{:.1}", 
                indent_str, text, layout.location.x, layout.location.y, layout.size.width, layout.size.height);
        }
        None => {
            println!("{}Node - Position: ({:.1}, {:.1}) Size: {:.1}x{:.1}", 
                indent_str, layout.location.x, layout.location.y, layout.size.width, layout.size.height);
        }
    }
    
    // Print children
    if let Ok(children) = taffy.children(node) {
        for child in children {
            print_layout_results(taffy, child, indent + 1);
        }
    }
}
