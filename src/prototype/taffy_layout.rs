//! Step 4: Convert each DOM node into a taffy::Style and build a TaffyTree
//!
//! This module converts computed CSS styles into Taffy layout styles and builds
//! a layout tree, marking text nodes with NodeContext::Text for proper layout calculation.

use super::style_cascade::ComputedStyles;
use markup5ever_rcdom::{Handle, NodeData};
use std::collections::HashMap;
use taffy::prelude::*;

#[derive(Debug)]
pub enum NodeContext {
    Element {
        tag_name: String,
        id: Option<String>,
        classes: Vec<String>,
    },
    Text(String), // Text content
}

#[derive(Debug)]
pub struct LayoutTree {
    pub taffy: TaffyTree<NodeContext>,
    pub root_node: NodeId,
    pub _node_map: HashMap<String, NodeId>, // For debugging/reference
}

pub fn build_taffy_tree(handle: &Handle, computed_styles: &[ComputedStyles]) -> LayoutTree {
    let mut taffy = TaffyTree::new();
    let mut node_map = HashMap::new();
    let mut style_map = HashMap::new();

    // Create a lookup map for computed styles
    for computed in computed_styles {
        let key = format!(
            "{}_{:?}_{:?}",
            computed.element_name, computed.element_id, computed.element_classes
        );
        style_map.insert(key, computed);
    }

    let root_node = build_taffy_node_recursive(handle, &mut taffy, &style_map, &mut node_map, 0, false);

    LayoutTree {
        taffy,
        root_node,
        _node_map: node_map,
    }
}

fn should_skip_element(tag_name: &str) -> bool {
    matches!(tag_name, "head" | "style" | "script" | "meta" | "title" | "link")
}
fn build_taffy_node_recursive(
    handle: &Handle,
    taffy: &mut TaffyTree<NodeContext>,
    style_map: &HashMap<String, &ComputedStyles>,
    node_map: &mut HashMap<String, NodeId>,
    depth: usize,
    in_skipped_context: bool,
) -> NodeId {
    match &handle.data {
        NodeData::Element { name, attrs, .. } => {
            let element_name = name.local.to_string();
            
            let is_skipped_element = should_skip_element(&element_name);
            let child_in_skipped_context = in_skipped_context || is_skipped_element;
            
            let attributes = attrs.borrow();

            // Extract element info for style lookup
            let mut element_id = None;
            let mut element_classes = Vec::new();

            for attr in attributes.iter() {
                let attr_name = attr.name.local.to_string();
                let attr_value = attr.value.to_string();

                match attr_name.as_str() {
                    "id" => element_id = Some(attr_value),
                    "class" => {
                        element_classes = attr_value
                            .split_whitespace()
                            .map(|s| s.to_string())
                            .collect()
                    }
                    _ => {}
                }
            }

            // Find computed styles for this element
            let style_key = format!("{}_{:?}_{:?}", element_name, element_id, element_classes);
            let computed_styles = style_map.get(&style_key).copied();

            // Convert CSS properties to Taffy style
            let taffy_style = css_to_taffy_style(computed_styles);

            // Create child nodes first
            let mut children = Vec::new();
            for child in handle.children.borrow().iter() {
                let child_node = build_taffy_node_recursive(
                    child,
                    taffy,
                    style_map,
                    node_map,
                    depth + 1,
                    child_in_skipped_context
                );
                children.push(child_node);
            }

            // Create the node with computed style and children
            let node_context = NodeContext::Element {
                tag_name: element_name.clone(),
                id: element_id.clone(),
                classes: element_classes.clone(),
            };
            let node = taffy.new_with_children(taffy_style, &children).unwrap();
            
            // Set the node context so it can be retrieved later
            taffy.set_node_context(node, Some(node_context)).unwrap();

            // Store in node map for reference
            let node_key = format!("{}_{}", element_name, depth);
            node_map.insert(node_key, node);

            node
        }
        NodeData::Text { contents } => {
            let text_content = contents.borrow().to_string();
            let trimmed = text_content.trim();

            // Skip text nodes that are in a skipped context (inside head, style, etc.)
            if in_skipped_context || trimmed.is_empty() {
                // Create invisible node for text in skipped contexts
                let hidden_style = Style {
                    display: Display::None,
                    ..Default::default()
                };
                taffy.new_leaf(hidden_style).unwrap()
            } else {
                // Text nodes get minimal styling - they're leaf nodes
                let text_style = Style {
                    display: Display::Block,
                    ..Default::default()
                };

                let node_context = NodeContext::Text(trimmed.to_string());
                let node = taffy.new_leaf(text_style).unwrap();
                taffy.set_node_context(node, Some(node_context)).unwrap();

                node
            }
        }
        NodeData::Document => {
            // Document root - process children
            let mut children = Vec::new();
            for child in handle.children.borrow().iter() {
                let child_node = build_taffy_node_recursive(
                    child,
                    taffy,
                    style_map,
                    node_map,
                    depth + 1,
                    in_skipped_context
                );
                children.push(child_node);
            }

            let root_style = Style {
                display: Display::Block,
                size: Size {
                    width: length(800.0), // Default viewport width
                    height: auto(),
                },
                ..Default::default()
            };

            let node_context = NodeContext::Element {
                tag_name: "document".to_string(),
                id: None,
                classes: Vec::new(),
            };
            let node = taffy.new_with_children(root_style, &children).unwrap();
            taffy.set_node_context(node, Some(node_context)).unwrap();

            node
        }
        _ => {
            // Other node types (comments, etc.) - create minimal nodes
            let minimal_style = Style {
                display: Display::None,
                ..Default::default()
            };
            taffy.new_leaf(minimal_style).unwrap()
        }
    }
}

fn css_to_taffy_style(computed_styles: Option<&ComputedStyles>) -> Style {
    let mut style = Style {
        display: Display::Block, // Default to block layout for proper document flow
        flex_direction: FlexDirection::Column, // Stack elements vertically
        ..Default::default()
    };

    if let Some(computed) = computed_styles {
        for (property, value) in &computed.styles {
            match property.as_str() {
                "display" => {
                    style.display = match value.as_str() {
                        "block" => Display::Block,
                        "flex" => Display::Flex,
                        "grid" => Display::Grid,
                        "none" => Display::None,
                        _ => Display::Block, // Default
                    };
                }
                "width" => {
                    if let Some(width_val) = parse_dimension_value(value) {
                        style.size.width = width_val;
                    }
                }
                "height" => {
                    if let Some(height_val) = parse_dimension_value(value) {
                        style.size.height = height_val;
                    }
                }
                "margin" => {
                    if let Some(margin_val) = parse_length_percentage_auto_value(value) {
                        style.margin = Rect {
                            left: margin_val,
                            right: margin_val,
                            top: margin_val,
                            bottom: margin_val,
                        };
                    }
                }
                "margin-top" => {
                    if let Some(val) = parse_length_percentage_auto_value(value) {
                        style.margin.top = val;
                    }
                }
                "margin-right" => {
                    if let Some(val) = parse_length_percentage_auto_value(value) {
                        style.margin.right = val;
                    }
                }
                "margin-bottom" => {
                    if let Some(val) = parse_length_percentage_auto_value(value) {
                        style.margin.bottom = val;
                    }
                }
                "margin-left" => {
                    if let Some(val) = parse_length_percentage_auto_value(value) {
                        style.margin.left = val;
                    }
                }
                "padding" => {
                    if let Some(padding_val) = parse_length_percentage_value(value) {
                        style.padding = Rect {
                            left: padding_val,
                            right: padding_val,
                            top: padding_val,
                            bottom: padding_val,
                        };
                    }
                }
                "padding-top" => {
                    if let Some(val) = parse_length_percentage_value(value) {
                        style.padding.top = val;
                    }
                }
                "padding-right" => {
                    if let Some(val) = parse_length_percentage_value(value) {
                        style.padding.right = val;
                    }
                }
                "padding-bottom" => {
                    if let Some(val) = parse_length_percentage_value(value) {
                        style.padding.bottom = val;
                    }
                }
                "padding-left" => {
                    if let Some(val) = parse_length_percentage_value(value) {
                        style.padding.left = val;
                    }
                }
                "flex-direction" => {
                    style.flex_direction = match value.as_str() {
                        "row" => FlexDirection::Row,
                        "row-reverse" => FlexDirection::RowReverse,
                        "column" => FlexDirection::Column,
                        "column-reverse" => FlexDirection::ColumnReverse,
                        _ => FlexDirection::Row,
                    };
                }
                "justify-content" => {
                    style.justify_content = match value.as_str() {
                        "flex-start" | "start" => Some(JustifyContent::Start),
                        "flex-end" | "end" => Some(JustifyContent::End),
                        "center" => Some(JustifyContent::Center),
                        "space-between" => Some(JustifyContent::SpaceBetween),
                        "space-around" => Some(JustifyContent::SpaceAround),
                        "space-evenly" => Some(JustifyContent::SpaceEvenly),
                        _ => None,
                    };
                }
                "align-items" => {
                    style.align_items = match value.as_str() {
                        "flex-start" | "start" => Some(AlignItems::Start),
                        "flex-end" | "end" => Some(AlignItems::End),
                        "center" => Some(AlignItems::Center),
                        "stretch" => Some(AlignItems::Stretch),
                        "baseline" => Some(AlignItems::Baseline),
                        _ => None,
                    };
                }
                _ => {
                    // Other CSS properties not directly supported by Taffy
                    // Store them for later use in rendering (colors, fonts, etc.)
                }
            }
        }
    } else {
        // Default styles for elements without computed styles
        style.display = Display::Block;
    }

    style
}

fn parse_dimension_value(value: &str) -> Option<Dimension> {
    let value = value.trim();

    if value == "auto" {
        return Some(auto());
    }

    if value.ends_with("px") {
        if let Ok(px_value) = value.trim_end_matches("px").parse::<f32>() {
            return Some(length(px_value));
        }
    }

    if value.ends_with("%") {
        if let Ok(percent_value) = value.trim_end_matches("%").parse::<f32>() {
            return Some(percent(percent_value / 100.0));
        }
    }

    // Try parsing as just a number (assume pixels)
    if let Ok(num_value) = value.parse::<f32>() {
        return Some(length(num_value));
    }

    None
}

fn parse_length_percentage_auto_value(value: &str) -> Option<LengthPercentageAuto> {
    let value = value.trim();

    if value == "auto" {
        return Some(LengthPercentageAuto::AUTO);
    }

    if value.ends_with("px") {
        if let Ok(px_value) = value.trim_end_matches("px").parse::<f32>() {
            return Some(LengthPercentageAuto::length(px_value));
        }
    }

    if value.ends_with("%") {
        if let Ok(percent_value) = value.trim_end_matches("%").parse::<f32>() {
            return Some(LengthPercentageAuto::percent(percent_value / 100.0));
        }
    }

    // Try parsing as just a number (assume pixels)
    if let Ok(num_value) = value.parse::<f32>() {
        return Some(LengthPercentageAuto::length(num_value));
    }

    None
}

fn parse_length_percentage_value(value: &str) -> Option<LengthPercentage> {
    let value = value.trim();

    if value.ends_with("px") {
        if let Ok(px_value) = value.trim_end_matches("px").parse::<f32>() {
            return Some(LengthPercentage::length(px_value));
        }
    }

    if value.ends_with("%") {
        if let Ok(percent_value) = value.trim_end_matches("%").parse::<f32>() {
            return Some(LengthPercentage::percent(percent_value / 100.0));
        }
    }

    // Try parsing as just a number (assume pixels)
    if let Ok(num_value) = value.parse::<f32>() {
        return Some(LengthPercentage::length(num_value));
    }

    None
}

/// Print layout tree structure for debugging
///
/// # Arguments
/// * `layout_tree` - Layout tree to print
pub fn print_taffy_tree(layout_tree: &LayoutTree) {
    println!("=== Taffy Layout Tree ===");
    print_taffy_node(&layout_tree.taffy, layout_tree.root_node, 0);
}

fn print_taffy_node(taffy: &TaffyTree<NodeContext>, node: NodeId, indent: usize) {
    let indent_str = "  ".repeat(indent);
    let style = taffy.style(node).unwrap();
    let context = taffy.get_node_context(node);

    match context {
        Some(NodeContext::Element { tag_name, .. }) => {
            println!(
                "{}Element: <{}> - Display: {:?}",
                indent_str, tag_name, style.display
            );
            if style.size.width != auto() {
                println!("{}  Width: {:?}", indent_str, style.size.width);
            }
            if style.size.height != auto() {
                println!("{}  Height: {:?}", indent_str, style.size.height);
            }
            let zero_margin = Rect {
                left: LengthPercentageAuto::ZERO,
                right: LengthPercentageAuto::ZERO,
                top: LengthPercentageAuto::ZERO,
                bottom: LengthPercentageAuto::ZERO,
            };
            if style.margin != zero_margin {
                println!("{}  Margin: {:?}", indent_str, style.margin);
            }
            let zero_padding = Rect {
                left: LengthPercentage::ZERO,
                right: LengthPercentage::ZERO,
                top: LengthPercentage::ZERO,
                bottom: LengthPercentage::ZERO,
            };
            if style.padding != zero_padding {
                println!("{}  Padding: {:?}", indent_str, style.padding);
            }
        }
        Some(NodeContext::Text(text)) => {
            println!("{}Text: \"{}\"", indent_str, text);
        }
        None => {
            println!("{}Node (no context)", indent_str);
        }
    }

    // Print children
    if let Ok(children) = taffy.children(node) {
        for child in children {
            print_taffy_node(taffy, child, indent + 1);
        }
    }
}
