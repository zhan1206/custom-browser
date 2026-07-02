// HTML Parser - Parses HTML into a DOM tree

pub mod tokenizer;
pub mod tree_builder;
pub mod dom;
pub mod entities;

pub use dom::{Document, Node, NodeType, NodeArena, ElementData};
pub use tokenizer::{Tokenizer, Token, Attribute};

use log::debug;

/// Main HTML parser
pub struct HTMLParser;

impl HTMLParser {
    pub fn new() -> Self {
        HTMLParser
    }

    /// Parse an HTML string into a Document
    pub fn parse(&self, html: &str) -> Document {
        debug!("HTMLParser: parsing {} bytes", html.len());
        
        // Step 1: Tokenize
        let tokens = Tokenizer::tokenize(html);
        debug!("HTMLParser: generated {} tokens", tokens.len());
        
        // Step 2: Build tree
        let mut builder = tree_builder::TreeBuilder::new();
        let document = builder.build(&tokens);
        
        debug!("HTMLParser: DOM tree built with {} nodes", builder.arena().node_count());
        
        document
    }
}

impl Default for HTMLParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_html() {
        let parser = HTMLParser::new();
        let html = "<html><head><title>Test</title></head><body><p>Hello</p></body></html>";
        let doc = parser.parse(html);
        assert!(doc.document_element.is_some());
    }

    #[test]
    fn test_parse_empty() {
        let parser = HTMLParser::new();
        let doc = parser.parse("");
        assert!(doc.document_element.is_none());
    }
}
