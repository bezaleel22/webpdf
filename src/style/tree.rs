//! # Style Tree Construction
//!
//! This module implements styled DOM tree construction that combines document structure
//! with computed styles for efficient layout and rendering operations.

use crate::parser::ParsedDocument;
use crate::style::{
    computed::{ComputedStyle, ComputedStyleSet},
    ElementId, StyleContext,
};
use crate::utils::{config::StyleConfig, WebPdfError, WebPdfResult};
use markup5ever_rcdom::{Handle, NodeData};
use std::collections::HashMap;

/// Builder for constructing styled DOM trees
#[derive(Debug)]
pub struct StyleTreeBuilder {
    /// Configuration for tree building
    config: StyleConfig,
    /// Performance metrics
    metrics: TreeBuildingMetrics,
}

/// Complete styled DOM tree with computed styles
#[derive(Debug)]
pub struct StyleTree {
    /// Root node of the styled tree
    pub root: StyledNode,
    /// Mapping from element IDs to styled nodes
    pub node_map: HashMap<ElementId, StyledNodeRef>,
    /// Tree metadata
    pub metadata: StyleTreeMetadata,
}

/// A single node in the styled DOM tree
#[derive(Debug, Clone)]
pub struct StyledNode {
    /// Unique node identifier
    pub node_id: ElementId,
    /// Node type information
    pub node_type: StyledNodeType,
    /// Computed styles for this node
    pub computed_style: ComputedStyle,
    /// Child nodes
    pub children: Vec<StyledNode>,
    /// Parent node reference (for traversal)
    pub parent_id: Option<ElementId>,
    /// Layout hints and cached data
    pub layout_cache: LayoutCache,
}

/// Reference to a styled node for efficient lookups
#[derive(Debug, Clone)]
pub struct StyledNodeRef {
    /// Node identifier
    pub node_id: ElementId,
    /// Path to node in tree (for quick access)
    pub tree_path: Vec<usize>,
}

/// Type of styled node
#[derive(Debug, Clone)]
pub enum StyledNodeType {
    /// HTML element node
    Element {
        /// Tag name
        tag_name: String,
        /// Element attributes
        attributes: HashMap<String, String>,
    },
    /// Text node
    Text {
        /// Text content
        content: String,
        /// Whether text needs shaping
        needs_shaping: bool,
    },
    /// Generated content (pseudo-elements)
    Generated {
        /// Type of generated content
        content_type: GeneratedContentType,
        /// Generated content
        content: String,
    },
    /// Document root
    Document,
}

/// Types of generated content
#[derive(Debug, Clone)]
pub enum GeneratedContentType {
    /// ::before pseudo-element
    Before,
    /// ::after pseudo-element
    After,
    /// ::first-line pseudo-element
    FirstLine,
    /// ::first-letter pseudo-element
    FirstLetter,
}

/// Cached layout data for performance
#[derive(Debug, Clone, Default)]
pub struct LayoutCache {
    /// Whether layout is dirty and needs recomputation
    pub dirty: bool,
    /// Cached intrinsic size
    pub intrinsic_size: Option<(f32, f32)>,
    /// Cached layout bounds
    pub layout_bounds: Option<LayoutBounds>,
    /// Text measurement cache
    pub text_metrics: Option<TextMetrics>,
}

/// Layout bounds for a styled node
#[derive(Debug, Clone)]
pub struct LayoutBounds {
    /// X position
    pub x: f32,
    /// Y position
    pub y: f32,
    /// Width
    pub width: f32,
    /// Height
    pub height: f32,
}

/// Text measurement data
#[derive(Debug, Clone)]
pub struct TextMetrics {
    /// Text width
    pub width: f32,
    /// Text height
    pub height: f32,
    /// Baseline offset
    pub baseline: f32,
    /// Line count
    pub line_count: usize,
}

/// Metadata about the styled tree
#[derive(Debug)]
pub struct StyleTreeMetadata {
    /// Total number of styled nodes
    pub node_count: usize,
    /// Tree depth
    pub max_depth: usize,
    /// Number of text nodes
    pub text_node_count: usize,
    /// Number of element nodes
    pub element_node_count: usize,
    /// Construction time in milliseconds
    pub construction_time_ms: u64,
}

/// Performance metrics for tree building
#[derive(Debug, Default)]
pub struct TreeBuildingMetrics {
    /// Total trees built
    pub trees_built: u64,
    /// Total construction time
    pub total_construction_time_ms: u64,
    /// Average construction time per tree
    pub avg_construction_time_ms: f64,
    /// Peak memory usage during construction
    pub peak_memory_usage: usize,
}

impl StyleTreeBuilder {
    /// Create a new style tree builder
    pub fn new(config: StyleConfig) -> Self {
        Self {
            config,
            metrics: TreeBuildingMetrics::default(),
        }
    }

    /// Build a styled tree from document and computed styles
    pub fn build_tree(
        &mut self,
        document: &ParsedDocument,
        computed_styles: &ComputedStyleSet,
        context: &StyleContext,
    ) -> WebPdfResult<StyleTree> {
        let start_time = std::time::Instant::now();

        // Initialize tree building state
        let mut element_id = 0;
        let mut node_map = HashMap::new();
        let mut metadata = StyleTreeMetadata {
            node_count: 0,
            max_depth: 0,
            text_node_count: 0,
            element_node_count: 0,
            construction_time_ms: 0,
        };

        // Build the styled tree recursively
        let root = self.build_styled_node_recursive(
            &document.dom.document,
            None,
            &mut element_id,
            computed_styles,
            &mut node_map,
            &mut metadata,
            0,
            context,
        )?;

        // Finalize metadata
        metadata.construction_time_ms = start_time.elapsed().as_millis() as u64;
        metadata.node_count = element_id;

        // Update metrics
        self.metrics.trees_built += 1;
        self.metrics.total_construction_time_ms += metadata.construction_time_ms;
        self.metrics.avg_construction_time_ms =
            self.metrics.total_construction_time_ms as f64 / self.metrics.trees_built as f64;

        Ok(StyleTree {
            root,
            node_map,
            metadata,
        })
    }

    /// Build a styled node recursively
    fn build_styled_node_recursive(
        &self,
        handle: &Handle,
        parent_id: Option<ElementId>,
        element_id: &mut ElementId,
        computed_styles: &ComputedStyleSet,
        node_map: &mut HashMap<ElementId, StyledNodeRef>,
        metadata: &mut StyleTreeMetadata,
        depth: usize,
        context: &StyleContext,
    ) -> WebPdfResult<StyledNode> {
        let current_id = *element_id;
        *element_id += 1;

        // Update metadata
        metadata.max_depth = metadata.max_depth.max(depth);

        // Determine node type and create styled node
        let (node_type, computed_style) = match &handle.data {
            NodeData::Element { name, attrs, .. } => {
                metadata.element_node_count += 1;

                let tag_name = name.local.to_string();
                let attributes = attrs.borrow();
                let mut attr_map = HashMap::new();

                for attr in attributes.iter() {
                    attr_map.insert(attr.name.local.to_string(), attr.value.to_string());
                }

                let node_type = StyledNodeType::Element {
                    tag_name,
                    attributes: attr_map,
                };

                // Get computed style for this element
                let computed_style = computed_styles
                    .get_style(current_id)
                    .cloned()
                    .unwrap_or_else(|| self.create_default_computed_style(current_id));

                (node_type, computed_style)
            }
            NodeData::Text { contents } => {
                metadata.text_node_count += 1;

                let content = contents.borrow().to_string();
                let needs_shaping = self.text_needs_shaping(&content);

                let node_type = StyledNodeType::Text {
                    content,
                    needs_shaping,
                };

                // Text nodes inherit styles from parent
                let computed_style = if let Some(parent_id) = parent_id {
                    computed_styles
                        .get_style(parent_id)
                        .cloned()
                        .unwrap_or_else(|| self.create_default_computed_style(current_id))
                } else {
                    self.create_default_computed_style(current_id)
                };

                (node_type, computed_style)
            }
            NodeData::Document => {
                let node_type = StyledNodeType::Document;
                let computed_style = self.create_default_computed_style(current_id);
                (node_type, computed_style)
            }
            _ => {
                // Skip other node types (comments, processing instructions, etc.)
                return self.build_styled_node_recursive(
                    &handle.children.borrow()[0], // Process first child if available
                    parent_id,
                    element_id,
                    computed_styles,
                    node_map,
                    metadata,
                    depth,
                    context,
                );
            }
        };

        // Build child nodes
        let mut children = Vec::new();
        for child_handle in handle.children.borrow().iter() {
            let child_node = self.build_styled_node_recursive(
                child_handle,
                Some(current_id),
                element_id,
                computed_styles,
                node_map,
                metadata,
                depth + 1,
                context,
            )?;
            children.push(child_node);
        }

        // Create styled node
        let styled_node = StyledNode {
            node_id: current_id,
            node_type,
            computed_style,
            children,
            parent_id,
            layout_cache: LayoutCache::default(),
        };

        // Add to node map for quick lookup
        node_map.insert(
            current_id,
            StyledNodeRef {
                node_id: current_id,
                tree_path: self.calculate_tree_path(current_id, parent_id, node_map),
            },
        );

        Ok(styled_node)
    }

    /// Create a default computed style for nodes without explicit styles
    fn create_default_computed_style(&self, element_id: ElementId) -> ComputedStyle {
        use crate::style::computed::{ColorValue, LengthUnit, PropertyValue};

        let mut properties = HashMap::new();

        // Basic default styles
        properties.insert(
            "color".to_string(),
            PropertyValue::Color(ColorValue {
                r: 0,
                g: 0,
                b: 0,
                alpha: 1.0,
            }),
        );
        properties.insert(
            "font-family".to_string(),
            PropertyValue::FontFamily(vec!["serif".to_string()]),
        );
        properties.insert(
            "font-size".to_string(),
            PropertyValue::Length(16.0, LengthUnit::Px),
        );
        properties.insert(
            "font-weight".to_string(),
            PropertyValue::Keyword("normal".to_string()),
        );
        properties.insert(
            "display".to_string(),
            PropertyValue::Keyword("block".to_string()),
        );

        ComputedStyle {
            element_id,
            properties,
            element_info: crate::style::computed::ElementInfo {
                tag_name: "default".to_string(),
                id: None,
                classes: Vec::new(),
                attributes: HashMap::new(),
            },
            specificity_map: HashMap::new(),
        }
    }

    /// Check if text content needs complex shaping
    pub fn text_needs_shaping(&self, content: &str) -> bool {
        // Simple heuristic - check for non-ASCII characters that might need shaping
        content
            .chars()
            .any(|c| !c.is_ascii() || c.is_ascii_control())
    }

    /// Calculate tree path for efficient node access
    fn calculate_tree_path(
        &self,
        _node_id: ElementId,
        _parent_id: Option<ElementId>,
        _node_map: &HashMap<ElementId, StyledNodeRef>,
    ) -> Vec<usize> {
        // Simplified implementation - in production this would maintain actual tree paths
        Vec::new()
    }

    /// Get performance metrics
    pub fn metrics(&self) -> &TreeBuildingMetrics {
        &self.metrics
    }

    /// Reset performance metrics
    pub fn reset_metrics(&mut self) {
        self.metrics = TreeBuildingMetrics::default();
    }
}

impl StyleTree {
    /// Get a styled node by ID
    pub fn get_node(&self, node_id: ElementId) -> Option<&StyledNode> {
        self.find_node_recursive(&self.root, node_id)
    }

    /// Find a node recursively in the tree
    fn find_node_recursive<'a>(
        &'a self,
        node: &'a StyledNode,
        target_id: ElementId,
    ) -> Option<&'a StyledNode> {
        if node.node_id == target_id {
            return Some(node);
        }

        for child in &node.children {
            if let Some(found) = self.find_node_recursive(child, target_id) {
                return Some(found);
            }
        }

        None
    }

    /// Get all text nodes in the tree
    pub fn text_nodes(&self) -> Vec<&StyledNode> {
        let mut text_nodes = Vec::new();
        self.collect_text_nodes_recursive(&self.root, &mut text_nodes);
        text_nodes
    }

    /// Collect text nodes recursively
    fn collect_text_nodes_recursive<'a>(
        &self,
        node: &'a StyledNode,
        text_nodes: &mut Vec<&'a StyledNode>,
    ) {
        if matches!(node.node_type, StyledNodeType::Text { .. }) {
            text_nodes.push(node);
        }

        for child in &node.children {
            self.collect_text_nodes_recursive(child, text_nodes);
        }
    }

    /// Get all element nodes with a specific tag name
    pub fn elements_by_tag(&self, tag_name: &str) -> Vec<&StyledNode> {
        let mut elements = Vec::new();
        self.collect_elements_by_tag_recursive(&self.root, tag_name, &mut elements);
        elements
    }

    /// Collect elements by tag name recursively
    fn collect_elements_by_tag_recursive<'a>(
        &self,
        node: &'a StyledNode,
        tag_name: &str,
        elements: &mut Vec<&'a StyledNode>,
    ) {
        if let StyledNodeType::Element {
            tag_name: node_tag, ..
        } = &node.node_type
        {
            if node_tag == tag_name {
                elements.push(node);
            }
        }

        for child in &node.children {
            self.collect_elements_by_tag_recursive(child, tag_name, elements);
        }
    }
    /// Invalidate layout cache for all nodes
    pub fn invalidate_layout_cache(&mut self) {
        Self::invalidate_layout_cache_recursive(&mut self.root);
    }

    /// Invalidate layout cache recursively
    fn invalidate_layout_cache_recursive(node: &mut StyledNode) {
        node.layout_cache.dirty = true;
        node.layout_cache.intrinsic_size = None;
        node.layout_cache.layout_bounds = None;
        node.layout_cache.text_metrics = None;

        for child in &mut node.children {
            Self::invalidate_layout_cache_recursive(child);
        }
    }

    /// Get tree statistics
    pub fn statistics(&self) -> StyleTreeStatistics {
        StyleTreeStatistics {
            total_nodes: self.metadata.node_count,
            element_nodes: self.metadata.element_node_count,
            text_nodes: self.metadata.text_node_count,
            max_depth: self.metadata.max_depth,
            construction_time_ms: self.metadata.construction_time_ms,
        }
    }
}

/// Statistics about a styled tree
#[derive(Debug)]
pub struct StyleTreeStatistics {
    /// Total number of nodes
    pub total_nodes: usize,
    /// Number of element nodes
    pub element_nodes: usize,
    /// Number of text nodes
    pub text_nodes: usize,
    /// Maximum tree depth
    pub max_depth: usize,
    /// Construction time in milliseconds
    pub construction_time_ms: u64,
}

impl StyledNode {
    /// Check if this node has a specific CSS class
    pub fn has_class(&self, class_name: &str) -> bool {
        if let StyledNodeType::Element { attributes, .. } = &self.node_type {
            if let Some(class_attr) = attributes.get("class") {
                return class_attr.split_whitespace().any(|c| c == class_name);
            }
        }
        false
    }

    /// Get attribute value
    pub fn get_attribute(&self, attr_name: &str) -> Option<&String> {
        if let StyledNodeType::Element { attributes, .. } = &self.node_type {
            attributes.get(attr_name)
        } else {
            None
        }
    }

    /// Check if node is a text node
    pub fn is_text_node(&self) -> bool {
        matches!(self.node_type, StyledNodeType::Text { .. })
    }

    /// Check if node is an element node
    pub fn is_element_node(&self) -> bool {
        matches!(self.node_type, StyledNodeType::Element { .. })
    }

    /// Get text content if this is a text node
    pub fn text_content(&self) -> Option<&str> {
        if let StyledNodeType::Text { content, .. } = &self.node_type {
            Some(content)
        } else {
            None
        }
    }

    /// Get tag name if this is an element node
    pub fn tag_name(&self) -> Option<&str> {
        if let StyledNodeType::Element { tag_name, .. } = &self.node_type {
            Some(tag_name)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::computed::ComputedStyleSet;

    #[test]
    fn test_styled_node_creation() {
        let node = StyledNode {
            node_id: 0,
            node_type: StyledNodeType::Element {
                tag_name: "div".to_string(),
                attributes: HashMap::new(),
            },
            computed_style: ComputedStyle {
                element_id: 0,
                properties: HashMap::new(),
                element_info: crate::style::computed::ElementInfo {
                    tag_name: "div".to_string(),
                    id: None,
                    classes: Vec::new(),
                    attributes: HashMap::new(),
                },
                specificity_map: HashMap::new(),
            },
            children: Vec::new(),
            parent_id: None,
            layout_cache: LayoutCache::default(),
        };

        assert!(node.is_element_node());
        assert!(!node.is_text_node());
        assert_eq!(node.tag_name(), Some("div"));
    }

    #[test]
    fn test_text_shaping_detection() {
        let config = StyleConfig::default();
        let builder = StyleTreeBuilder::new(config);

        assert!(!builder.text_needs_shaping("Hello World"));
        assert!(builder.text_needs_shaping("Hello 世界"));
        assert!(builder.text_needs_shaping("Text\nwith\tcontrol"));
    }

    #[test]
    fn test_tree_statistics() {
        let metadata = StyleTreeMetadata {
            node_count: 10,
            max_depth: 3,
            text_node_count: 4,
            element_node_count: 6,
            construction_time_ms: 50,
        };

        let tree = StyleTree {
            root: StyledNode {
                node_id: 0,
                node_type: StyledNodeType::Document,
                computed_style: ComputedStyle {
                    element_id: 0,
                    properties: HashMap::new(),
                    element_info: crate::style::computed::ElementInfo {
                        tag_name: "document".to_string(),
                        id: None,
                        classes: Vec::new(),
                        attributes: HashMap::new(),
                    },
                    specificity_map: HashMap::new(),
                },
                children: Vec::new(),
                parent_id: None,
                layout_cache: LayoutCache::default(),
            },
            node_map: HashMap::new(),
            metadata,
        };

        let stats = tree.statistics();
        assert_eq!(stats.total_nodes, 10);
        assert_eq!(stats.max_depth, 3);
        assert_eq!(stats.construction_time_ms, 50);
    }
}
