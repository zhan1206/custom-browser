// HTML Tree Builder - Converts token stream into DOM tree

use crate::tokenizer::Token;
use crate::dom::{Document, NodeType, NodeArena, NodeRef, ElementData, DocumentType};
use std::collections::HashMap;

/// Insertion modes for the HTML tree construction algorithm
#[derive(Debug, Clone, PartialEq)]
enum InsertionMode {
    Initial,
    BeforeHtml,
    BeforeHead,
    InHead,
    InHeadNoscript,
    AfterHead,
    InBody,
    Text,
    InTable,
    InTableBody,
    InRow,
    InCell,
    InSelect,
    AfterBody,
    AfterAfterBody,
}

/// The HTML tree builder
pub struct TreeBuilder {
    arena: NodeArena,
    document: NodeRef,
    open_elements: Vec<NodeRef>,
    insertion_mode: InsertionMode,
    head_element: Option<NodeRef>,
    form_element: Option<NodeRef>,
}

impl TreeBuilder {
    pub fn new() -> Self {
        let mut arena = NodeArena::new();
        let document = arena.add_node(NodeType::Document);
        
        TreeBuilder {
            arena,
            document,
            open_elements: Vec::new(),
            insertion_mode: InsertionMode::Initial,
            head_element: None,
            form_element: None,
        }
    }

    /// Build a DOM tree from tokens
    pub fn build(&mut self, tokens: &[Token]) -> Document {
        for token in tokens {
            self.process_token(token);
        }
        
        // Finish parsing
        self.finish();
        
        Document {
            doctype: None,
            document_element: self.arena.get(self.document)
                .children.first().copied(),
        }
    }

    /// Get a reference to the node arena
    pub fn arena(&self) -> &NodeArena {
        &self.arena
    }

    fn process_token(&mut self, token: &Token) {
        match self.insertion_mode {
            InsertionMode::Initial => self.handle_initial(token),
            InsertionMode::BeforeHtml => self.handle_before_html(token),
            InsertionMode::BeforeHead => self.handle_before_head(token),
            InsertionMode::InHead => self.handle_in_head(token),
            InsertionMode::InHeadNoscript => self.handle_in_head_noscript(token),
            InsertionMode::AfterHead => self.handle_after_head(token),
            InsertionMode::InBody => self.handle_in_body(token),
            InsertionMode::Text => self.handle_text(token),
            _ => {
                // Fallback: handle in body
                self.insertion_mode = InsertionMode::InBody;
                self.handle_in_body(token);
            }
        }
    }

    fn handle_initial(&mut self, token: &Token) {
        match token {
            Token::Doctype { .. } => {
                // Record doctype
                self.insertion_mode = InsertionMode::BeforeHtml;
            }
            _ => {
                // If no doctype, switch to before html anyway
                self.insertion_mode = InsertionMode::BeforeHtml;
                self.process_token(token); // Re-process
            }
        }
    }

    fn handle_before_html(&mut self, token: &Token) {
        match token {
            Token::Doctype { .. } => {
                // Ignore additional doctypes
            }
            Token::StartTag { name, .. } if name == "html" => {
                let node = self.create_element("html", &[]);
                self.arena.append_child(self.document, node);
                self.open_elements.push(node);
                self.insertion_mode = InsertionMode::BeforeHead;
            }
            Token::Character { data } if data.is_whitespace() => {
                // Ignore whitespace before html
            }
            _ => {
                // Implicit html element
                let node = self.create_element("html", &[]);
                self.arena.append_child(self.document, node);
                self.open_elements.push(node);
                self.insertion_mode = InsertionMode::BeforeHead;
                self.process_token(token); // Re-process
            }
        }
    }

    fn handle_before_head(&mut self, token: &Token) {
        match token {
            Token::StartTag { name, .. } if name == "head" => {
                let node = self.create_element("head", &[]);
                let html = *self.open_elements.last().unwrap();
                self.arena.append_child(html, node);
                self.open_elements.push(node);
                self.head_element = Some(node);
                self.insertion_mode = InsertionMode::InHead;
            }
            Token::Character { data } if data.is_whitespace() => {
                // Ignore whitespace
            }
            _ => {
                // Implicit head element
                let node = self.create_element("head", &[]);
                let html = *self.open_elements.last().unwrap();
                self.arena.append_child(html, node);
                self.open_elements.push(node);
                self.head_element = Some(node);
                self.insertion_mode = InsertionMode::InHead;
                self.process_token(token); // Re-process
            }
        }
    }

    fn handle_in_head(&mut self, token: &Token) {
        match token {
            Token::StartTag { name, attributes, .. } => {
                match name.as_str() {
                    "title" | "meta" | "link" | "style" | "script" | "base" | "noscript" => {
                        let attrs: Vec<(&str, &str)> = attributes.iter()
                            .map(|a| (a.name.as_str(), a.value.as_str()))
                            .collect();
                        let node = self.create_element(name, &attrs);
                        let head = self.head_element.unwrap_or(*self.open_elements.last().unwrap());
                        self.arena.append_child(head, node);
                        
                        // For <title>, switch to text mode
                        if name == "title" || name == "textarea" {
                            self.open_elements.push(node);
                            self.insertion_mode = InsertionMode::Text;
                        }
                    }
                    _ => {
                        // End head and re-process
                        self.close_head();
                        self.process_token(token);
                    }
                }
            }
            Token::EndTag { name } if name == "head" => {
                self.close_head();
            }
            Token::Character { data } if data.is_whitespace() => {
                // Ignore whitespace in head
            }
            _ => {
                // Implicit head end
                self.close_head();
                self.process_token(token);
            }
        }
    }

    fn handle_in_head_noscript(&mut self, token: &Token) {
        // Simplified noscript handling
        match token {
            Token::EndTag { name } if name == "noscript" => {
                self.open_elements.pop();
                self.insertion_mode = InsertionMode::InHead;
            }
            _ => {
                // Just add as text
            }
        }
    }

    fn handle_after_head(&mut self, token: &Token) {
        match token {
            Token::StartTag { name, .. } if name == "body" => {
                let node = self.create_element("body", &[]);
                let html = self.open_elements[0]; // html element
                self.arena.append_child(html, node);
                self.open_elements.push(node);
                self.insertion_mode = InsertionMode::InBody;
            }
            Token::StartTag { name, .. } if name == "frameset" => {
                // Frameset mode - not implemented
                let node = self.create_element("frameset", &[]);
                let html = self.open_elements[0];
                self.arena.append_child(html, node);
                self.open_elements.push(node);
                self.insertion_mode = InsertionMode::InBody;
            }
            Token::Character { data } if data.is_whitespace() => {
                // Ignore
            }
            _ => {
                // Implicit body
                let node = self.create_element("body", &[]);
                let html = self.open_elements[0];
                self.arena.append_child(html, node);
                self.open_elements.push(node);
                self.insertion_mode = InsertionMode::InBody;
                self.process_token(token);
            }
        }
    }

    fn handle_in_body(&mut self, token: &Token) {
        match token {
            Token::StartTag { name, attributes, self_closing } => {
                let attrs: Vec<(&str, &str)> = attributes.iter()
                    .map(|a| (a.name.as_str(), a.value.as_str()))
                    .collect();
                let node = self.create_element(name, &attrs);
                
                let parent = self.current_node();
                self.arena.append_child(parent, node);
                
                if !self_closing && !is_void_element(name) {
                    self.open_elements.push(node);
                }
            }
            Token::EndTag { name } => {
                // Find and close the matching element
                self.close_element(name);
            }
            Token::Character { data } => {
                let text = NodeType::Text(data.to_string());
                let node = self.arena.add_node(text);
                let parent = self.current_node();
                self.arena.append_child(parent, node);
            }
            Token::Text { data } => {
                if !data.trim().is_empty() || !data.is_empty() {
                    let text = NodeType::Text(data.clone());
                    let node = self.arena.add_node(text);
                    let parent = self.current_node();
                    self.arena.append_child(parent, node);
                }
            }
            Token::Comment { data } => {
                let comment = NodeType::Comment(data.clone());
                let node = self.arena.add_node(comment);
                let parent = self.current_node();
                self.arena.append_child(parent, node);
            }
            Token::EOF => {
                // End of file
            }
            _ => {
                // Ignore other tokens in body
            }
        }
    }

    fn handle_text(&mut self, token: &Token) {
        match token {
            Token::Character { data } => {
                let text = NodeType::Text(data.to_string());
                let node = self.arena.add_node(text);
                let parent = self.current_node();
                self.arena.append_child(parent, node);
            }
            Token::Text { data } => {
                let text = NodeType::Text(data.clone());
                let node = self.arena.add_node(text);
                let parent = self.current_node();
                self.arena.append_child(parent, node);
            }
            Token::EndTag { .. } | Token::EOF => {
                self.open_elements.pop();
                self.insertion_mode = InsertionMode::InHead;
            }
            _ => {}
        }
    }

    // ============================================================
    // Helpers
    // ============================================================

    fn current_node(&self) -> NodeRef {
        *self.open_elements.last().unwrap_or(&self.document)
    }

    fn create_element(&self, tag_name: &str, attributes: &[(&str, &str)]) -> NodeRef {
        let attrs: HashMap<String, String> = attributes.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        
        let element = NodeType::Element(ElementData {
            tag_name: tag_name.to_string(),
            attributes: attrs,
        });
        
        self.arena.nodes.len() // Return the index that will be assigned
    }

    fn close_head(&mut self) {
        // Pop head from open elements
        if let Some(pos) = self.open_elements.iter().position(|&n| {
            if let NodeType::Element(ref e) = self.arena.get(n).node_type {
                e.tag_name == "head"
            } else { false }
        }) {
            self.open_elements.truncate(pos);
        }
        self.insertion_mode = InsertionMode::AfterHead;
    }

    fn close_element(&mut self, tag_name: &str) {
        // Find the matching open element and close everything above it
        if let Some(pos) = self.open_elements.iter().rposition(|&n| {
            if let NodeType::Element(ref e) = self.arena.get(n).node_type {
                e.tag_name == tag_name
            } else { false }
        }) {
            self.open_elements.truncate(pos);
        }
    }

    fn finish(&mut self) {
        // Close all open elements
        self.open_elements.clear();
    }
}

/// Check if an HTML element is void (self-closing by nature)
fn is_void_element(tag: &str) -> bool {
    matches!(tag, 
        "area" | "base" | "br" | "col" | "embed" | "hr" | 
        "img" | "input" | "link" | "meta" | "param" | "source" | 
        "track" | "wbr"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenizer::Tokenizer;

    #[test]
    fn test_build_simple_document() {
        let html = "<html><head><title>Test</title></head><body><p>Hello</p></body></html>";
        let tokens = Tokenizer::tokenize(html);
        let mut builder = TreeBuilder::new();
        let doc = builder.build(&tokens);
        
        assert!(doc.document_element.is_some());
        assert!(builder.arena().node_count() > 3);
    }

    #[test]
    fn test_build_without_head() {
        let html = "<html><body><h1>Title</h1></body></html>";
        let tokens = Tokenizer::tokenize(html);
        let mut builder = TreeBuilder::new();
        let doc = builder.build(&tokens);
        
        assert!(doc.document_element.is_some());
    }
}
