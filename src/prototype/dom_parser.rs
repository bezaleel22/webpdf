//! Step 1: Parse HTML with html5ever → build DOM node graph
//!
//! This module handles parsing HTML content into a structured DOM tree using html5ever.
//! It provides functions to read HTML files and convert them into a traversable node structure.

use html5ever::tendril::TendrilSink;
use html5ever::parse_document;
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use std::default::Default;
use std::fs;

/// Parse HTML file into a DOM tree structure
///
/// # Arguments
/// * `file_path` - Path to the HTML file to parse
///
/// # Returns
/// A DOM tree representation of the HTML content
///
/// # Panics
/// Panics if the file cannot be read
pub fn parse_html_to_dom(file_path: &str) -> RcDom {
    let html = fs::read_to_string(file_path)
        .expect("Failed to read HTML file");
    
    let dom: RcDom = parse_document(RcDom::default(), Default::default())
        .from_utf8()
        .read_from(&mut html.as_bytes())
        .unwrap();

    dom
}

/// Parse HTML from a string instead of a file
pub fn parse_html_from_string(html_content: &str) -> RcDom {
    let dom: RcDom = parse_document(RcDom::default(), Default::default())
        .from_utf8()
        .read_from(&mut html_content.as_bytes())
        .unwrap();
    
    dom
}

/// Type aliases for backwards compatibility
///
/// Handle representing a DOM document
pub type Document = Handle;
/// Handle representing a DOM node
pub type Node = Handle;
/// Node data type for DOM nodes
pub type NodeType = NodeData;
/// Result type for DOM parsing operations
pub type DomParseResult = RcDom;

/// Print DOM tree structure for debugging
///
/// # Arguments
/// * `handle` - DOM node handle to print
/// * `indent` - Current indentation level for pretty printing
pub fn print_dom(handle: &Handle, indent: usize) {
    let node = handle;
    let indent_str = "  ".repeat(indent);
    
    match &node.data {
        NodeData::Document => {
            println!("{}Document", indent_str);
        }
        NodeData::Doctype { name, public_id, system_id } => {
            println!("{}DOCTYPE: {} (public: {}, system: {})", 
                indent_str, name, public_id, system_id);
        }
        NodeData::Text { contents } => {
            let text = contents.borrow();
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                println!("{}Text: \"{}\"", indent_str, trimmed);
            }
        }
        NodeData::Comment { contents } => {
            println!("{}Comment: \"{}\"", indent_str, contents);
        }
        NodeData::Element { name, attrs, .. } => {
            let tag_name = &name.local;
            let attributes = attrs.borrow();
            
            if attributes.is_empty() {
                println!("{}<{}>", indent_str, tag_name);
            } else {
                print!("{}<{}", indent_str, tag_name);
                for attr in attributes.iter() {
                    print!(" {}=\"{}\"", attr.name.local, attr.value);
                }
                println!(">");
            }
        }
        NodeData::ProcessingInstruction { target, contents } => {
            println!("{}PI: {} \"{}\"", indent_str, target, contents);
        }
    }
    
    for child in node.children.borrow().iter() {
        print_dom(child, indent + 1);
    }
}