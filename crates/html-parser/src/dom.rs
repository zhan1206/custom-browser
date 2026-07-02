// DOM Tree Data Structures

use serde::Serialize;
use std::collections::HashMap;

/// Document - the root of the DOM tree
#[derive(Debug)]
pub struct Document {
    pub doctype: Option<DocumentType>,
    pub document_element: Option<NodeRef>,
}

/// Document type declaration
#[derive(Debug, Serialize)]
pub struct DocumentType {
    pub name: String,
    pub public_id: String,
    pub system_id: String,
}

/// Reference to a node in the arena
pub type NodeRef = usize;

/// Types of DOM nodes
#[derive(Debug)]
pub enum NodeType {
    Document,
    DocumentType,
    Element(ElementData),
    Text(String),
    Comment(String),
}

/// Element-specific data
#[derive(Debug, Serialize)]
pub struct ElementData {
    pub tag_name: String,
    pub attributes: HashMap<String, String>,
}

/// A DOM node
#[derive(Debug)]
pub struct Node {
    pub node_type: NodeType,
    pub parent: Option<NodeRef>,
    pub children: Vec<NodeRef>,
}

/// Node arena for efficient DOM storage
#[derive(Debug)]
pub struct NodeArena {
    nodes: Vec<Node>,
}

impl NodeArena {
    pub fn new() -> Self {
        NodeArena { nodes: Vec::new() }
    }

    /// Add a node to the arena and return its reference
    pub fn add_node(&mut self, node_type: NodeType) -> NodeRef {
        let index = self.nodes.len();
        self.nodes.push(Node {
            node_type,
            parent: None,
            children: Vec::new(),
        });
        index
    }

    /// Append a child node to a parent
    pub fn append_child(&mut self, parent: NodeRef, child: NodeRef) {
        self.nodes[child].parent = Some(parent);
        self.nodes[parent].children.push(child);
    }

    /// Get a reference to a node
    pub fn get(&self, node_ref: NodeRef) -> &Node {
        &self.nodes[node_ref]
    }

    /// Get a mutable reference to a node
    pub fn get_mut(&mut self, node_ref: NodeRef) -> &mut Node {
        &mut self.nodes[node_ref]
    }

    /// Get the number of nodes in the arena
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Iterate over all nodes
    pub fn iter(&self) -> impl Iterator<Item = &Node> {
        self.nodes.iter()
    }

    /// Get the root document node (always index 0)
    pub fn document_node(&self) -> Option<NodeRef> {
        if self.nodes.is_empty() { None } else { Some(0) }
    }
}

impl Default for NodeArena {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    /// Serialize the document to JSON for FFI transfer
    pub fn to_json(&self) -> String {
        // Return a simple representation
        String::from("{}") // Placeholder - full serialization to be implemented
    }

    /// Get text content of the document (simple text extraction)
    pub fn text_content(&self) -> String {
        String::new() // Placeholder
    }
}
