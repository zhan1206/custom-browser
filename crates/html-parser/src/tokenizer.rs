// HTML Tokenizer - State machine that converts HTML text into tokens

use serde::Serialize;

/// HTML Token types
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Token {
    Doctype {
        name: Option<String>,
        public_id: Option<String>,
        system_id: Option<String>,
    },
    StartTag {
        name: String,
        attributes: Vec<Attribute>,
        self_closing: bool,
    },
    EndTag {
        name: String,
    },
    Comment {
        data: String,
    },
    Character {
        data: char,
    },
    Text {
        data: String,
    },
    EOF,
}

/// HTML Attribute
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Attribute {
    pub name: String,
    pub value: String,
}

/// Tokenizer state machine states
#[derive(Debug, Clone, PartialEq)]
enum State {
    Data,
    TagOpen,
    EndTagOpen,
    TagName,
    BeforeAttributeName,
    AttributeName,
    AfterAttributeName,
    BeforeAttributeValue,
    AttributeValueDoubleQuoted,
    AttributeValueSingleQuoted,
    AttributeValueUnquoted,
    AfterAttributeValueQuoted,
    SelfClosingStartTag,
    MarkupDeclarationOpen,
    CommentStart,
    CommentStartDash,
    Comment,
    CommentEndDash,
    CommentEnd,
    Doctype,
    BeforeDoctypeName,
    DoctypeName,
    AfterDoctypeName,
}

/// HTML Tokenizer
pub struct Tokenizer {
    state: State,
    input: Vec<char>,
    pos: usize,
    tokens: Vec<Token>,
    // Temporary buffers
    buffer: String,
    current_tag_name: String,
    current_attrs: Vec<Attribute>,
    current_attr_name: String,
    current_attr_value: String,
}

impl Tokenizer {
    /// Tokenize an HTML string into a vector of tokens
    pub fn tokenize(html: &str) -> Vec<Token> {
        let mut tokenizer = Tokenizer {
            state: State::Data,
            input: html.chars().collect(),
            pos: 0,
            tokens: Vec::new(),
            buffer: String::new(),
            current_tag_name: String::new(),
            current_attrs: Vec::new(),
            current_attr_name: String::new(),
            current_attr_value: String::new(),
        };

        while tokenizer.pos < tokenizer.input.len() {
            let ch = tokenizer.current_char();
            tokenizer.process_char(ch);
        }

        // Flush any remaining text
        tokenizer.flush_text();
        
        // Add EOF token
        tokenizer.tokens.push(Token::EOF);
        
        tokenizer.tokens
    }

    fn current_char(&self) -> char {
        self.input[self.pos]
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    fn emit(&mut self, token: Token) {
        self.tokens.push(token);
    }

    fn emit_char(&mut self, ch: char) {
        self.buffer.push(ch);
    }

    fn flush_text(&mut self) {
        if !self.buffer.is_empty() {
            self.emit(Token::Text {
                data: std::mem::take(&mut self.buffer),
            });
        }
    }

    fn process_char(&mut self, ch: char) {
        match self.state {
            State::Data => self.process_data(ch),
            State::TagOpen => self.process_tag_open(ch),
            State::EndTagOpen => self.process_end_tag_open(ch),
            State::TagName => self.process_tag_name(ch),
            State::BeforeAttributeName => self.process_before_attribute_name(ch),
            State::AttributeName => self.process_attribute_name(ch),
            State::AfterAttributeName => self.process_after_attribute_name(ch),
            State::BeforeAttributeValue => self.process_before_attribute_value(ch),
            State::AttributeValueDoubleQuoted => self.process_attribute_value_double_quoted(ch),
            State::AttributeValueSingleQuoted => self.process_attribute_value_single_quoted(ch),
            State::AttributeValueUnquoted => self.process_attribute_value_unquoted(ch),
            State::AfterAttributeValueQuoted => self.process_after_attribute_value_quoted(ch),
            State::SelfClosingStartTag => self.process_self_closing_start_tag(ch),
            State::MarkupDeclarationOpen => self.process_markup_declaration_open(ch),
            State::CommentStart => self.process_comment_start(ch),
            State::CommentStartDash => self.process_comment_start_dash(ch),
            State::Comment => self.process_comment(ch),
            State::CommentEndDash => self.process_comment_end_dash(ch),
            State::CommentEnd => self.process_comment_end(ch),
            State::Doctype => self.process_doctype(ch),
            State::BeforeDoctypeName => self.process_before_doctype_name(ch),
            State::DoctypeName => self.process_doctype_name(ch),
            State::AfterDoctypeName => self.process_after_doctype_name(ch),
        }
    }

    // ============================================================
    // State handlers
    // ============================================================

    fn process_data(&mut self, ch: char) {
        if ch == '<' {
            self.flush_text();
            self.state = State::TagOpen;
        } else if ch == '&' {
            // Entity reference - simplified: just pass through
            self.emit_char(ch);
        } else {
            self.emit_char(ch);
        }
        self.advance();
    }

    fn process_tag_open(&mut self, ch: char) {
        if ch == '!' {
            self.state = State::MarkupDeclarationOpen;
        } else if ch == '/' {
            self.state = State::EndTagOpen;
        } else if ch.is_alphabetic() {
            self.state = State::TagName;
            self.current_tag_name.clear();
            self.current_tag_name.push(ch.to_ascii_lowercase());
            self.current_attrs.clear();
        } else if ch == '?' {
            // Bogus comment / processing instruction - skip
            self.state = State::Data; // Simplified
        } else {
            // Parse error: emit '<' and re-process
            self.emit_char('<');
            self.state = State::Data;
            return; // Don't advance, re-process current char
        }
        self.advance();
    }

    fn process_end_tag_open(&mut self, ch: char) {
        if ch.is_alphabetic() {
            self.state = State::TagName;
            self.current_tag_name.clear();
            self.current_tag_name.push(ch.to_ascii_lowercase());
        } else if ch == '>' {
            // Parse error
            self.state = State::Data;
        } else {
            // Bogus comment
            self.state = State::Data; // Simplified
        }
        self.advance();
    }

    fn process_tag_name(&mut self, ch: char) {
        if ch.is_whitespace() {
            self.state = State::BeforeAttributeName;
        } else if ch == '/' {
            self.state = State::SelfClosingStartTag;
        } else if ch == '>' {
            self.emit_start_tag();
            self.state = State::Data;
        } else if ch.is_alphabetic() || ch.is_digit(10) {
            self.current_tag_name.push(ch.to_ascii_lowercase());
        }
        self.advance();
    }

    fn process_before_attribute_name(&mut self, ch: char) {
        if ch.is_whitespace() {
            // Stay in same state
        } else if ch == '/' || ch == '>' {
            self.state = if ch == '/' { State::SelfClosingStartTag } else {
                self.emit_start_tag();
                State::Data
            };
        } else {
            self.state = State::AttributeName;
            self.current_attr_name.clear();
            self.current_attr_name.push(ch.to_ascii_lowercase());
        }
        self.advance();
    }

    fn process_attribute_name(&mut self, ch: char) {
        if ch.is_whitespace() || ch == '/' || ch == '>' {
            self.state = State::AfterAttributeName;
            self.pos -= 1; // Re-process
        } else if ch == '=' {
            self.state = State::BeforeAttributeValue;
        } else {
            self.current_attr_name.push(ch.to_ascii_lowercase());
        }
        self.advance();
    }

    fn process_after_attribute_name(&mut self, ch: char) {
        if ch.is_whitespace() {
            // Stay
        } else if ch == '/' {
            self.state = State::SelfClosingStartTag;
        } else if ch == '=' {
            self.state = State::BeforeAttributeValue;
        } else if ch == '>' {
            self.add_attribute();
            self.emit_start_tag();
            self.state = State::Data;
        } else {
            self.add_attribute();
            self.state = State::AttributeName;
            self.current_attr_name.clear();
            self.current_attr_name.push(ch.to_ascii_lowercase());
        }
        self.advance();
    }

    fn process_before_attribute_value(&mut self, ch: char) {
        if ch.is_whitespace() {
            // Stay
        } else if ch == '"' {
            self.state = State::AttributeValueDoubleQuoted;
            self.current_attr_value.clear();
        } else if ch == '\'' {
            self.state = State::AttributeValueSingleQuoted;
            self.current_attr_value.clear();
        } else if ch == '>' {
            self.add_attribute_with_value("");
            self.emit_start_tag();
            self.state = State::Data;
        } else {
            self.state = State::AttributeValueUnquoted;
            self.current_attr_value.clear();
            self.current_attr_value.push(ch);
        }
        self.advance();
    }

    fn process_attribute_value_double_quoted(&mut self, ch: char) {
        if ch == '"' {
            self.add_attribute();
            self.state = State::AfterAttributeValueQuoted;
        } else {
            self.current_attr_value.push(ch);
        }
        self.advance();
    }

    fn process_attribute_value_single_quoted(&mut self, ch: char) {
        if ch == '\'' {
            self.add_attribute();
            self.state = State::AfterAttributeValueQuoted;
        } else {
            self.current_attr_value.push(ch);
        }
        self.advance();
    }

    fn process_attribute_value_unquoted(&mut self, ch: char) {
        if ch.is_whitespace() {
            self.add_attribute();
            self.state = State::BeforeAttributeName;
        } else if ch == '>' {
            self.add_attribute();
            self.emit_start_tag();
            self.state = State::Data;
        } else {
            self.current_attr_value.push(ch);
        }
        self.advance();
    }

    fn process_after_attribute_value_quoted(&mut self, ch: char) {
        if ch.is_whitespace() {
            self.state = State::BeforeAttributeName;
        } else if ch == '/' {
            self.state = State::SelfClosingStartTag;
        } else if ch == '>' {
            self.emit_start_tag();
            self.state = State::Data;
        } else {
            // Parse error: re-process in BeforeAttributeName
            self.state = State::BeforeAttributeName;
            return;
        }
        self.advance();
    }

    fn process_self_closing_start_tag(&mut self, ch: char) {
        if ch == '>' {
            self.emit(Token::StartTag {
                name: std::mem::take(&mut self.current_tag_name),
                attributes: std::mem::take(&mut self.current_attrs),
                self_closing: true,
            });
            self.state = State::Data;
        } else {
            // Parse error: treat as normal start tag
            self.state = State::BeforeAttributeName;
            return;
        }
        self.advance();
    }

    fn process_markup_declaration_open(&mut self, ch: char) {
        // Check for <!-- (comment) or <!DOCTYPE
        if self.pos + 1 < self.input.len() && ch == '-' && self.input[self.pos + 1] == '-' {
            self.pos += 2;
            self.state = State::CommentStart;
        } else if ch == 'D' || ch == 'd' {
            self.state = State::Doctype;
            self.advance();
        } else {
            // Bogus comment
            self.state = State::Data;
            self.advance();
        }
    }

    fn process_comment_start(&mut self, ch: char) {
        if ch == '-' {
            self.state = State::CommentStartDash;
        } else if ch == '>' {
            // Empty comment
            self.emit(Token::Comment { data: String::new() });
            self.state = State::Data;
        } else {
            self.state = State::Comment;
            self.buffer.clear();
            self.buffer.push(ch);
        }
        self.advance();
    }

    fn process_comment_start_dash(&mut self, ch: char) {
        if ch == '-' {
            self.state = State::CommentEnd;
        } else if ch == '>' {
            self.emit(Token::Comment { data: String::new() });
            self.state = State::Data;
        } else {
            self.state = State::Comment;
            self.buffer.clear();
            self.buffer.push('-');
            self.buffer.push(ch);
        }
        self.advance();
    }

    fn process_comment(&mut self, ch: char) {
        if ch == '-' {
            self.state = State::CommentEndDash;
        } else {
            self.buffer.push(ch);
        }
        self.advance();
    }

    fn process_comment_end_dash(&mut self, ch: char) {
        if ch == '-' {
            self.state = State::CommentEnd;
        } else {
            self.buffer.push('-');
            self.buffer.push(ch);
            self.state = State::Comment;
        }
        self.advance();
    }

    fn process_comment_end(&mut self, ch: char) {
        if ch == '>' {
            self.emit(Token::Comment {
                data: std::mem::take(&mut self.buffer),
            });
            self.state = State::Data;
        } else if ch == '-' {
            // Stay in CommentEnd, eat extra dashes
        } else {
            self.buffer.push_str("--");
            self.buffer.push(ch);
            self.state = State::Comment;
        }
        self.advance();
    }

    fn process_doctype(&mut self, ch: char) {
        if ch.is_whitespace() {
            self.state = State::BeforeDoctypeName;
        } else {
            // Parse error
            self.state = State::BeforeDoctypeName;
            return;
        }
        self.advance();
    }

    fn process_before_doctype_name(&mut self, ch: char) {
        if ch.is_whitespace() {
            // Stay
        } else if ch == '>' {
            // Parse error
            self.emit(Token::Doctype {
                name: None,
                public_id: None,
                system_id: None,
            });
            self.state = State::Data;
        } else {
            self.state = State::DoctypeName;
            self.buffer.clear();
            self.buffer.push(ch.to_ascii_lowercase());
        }
        self.advance();
    }

    fn process_doctype_name(&mut self, ch: char) {
        if ch.is_whitespace() {
            self.state = State::AfterDoctypeName;
        } else if ch == '>' {
            self.emit(Token::Doctype {
                name: Some(std::mem::take(&mut self.buffer)),
                public_id: None,
                system_id: None,
            });
            self.state = State::Data;
        } else {
            self.buffer.push(ch.to_ascii_lowercase());
        }
        self.advance();
    }

    fn process_after_doctype_name(&mut self, ch: char) {
        if ch.is_whitespace() {
            // Stay
        } else if ch == '>' {
            self.emit(Token::Doctype {
                name: Some(std::mem::take(&mut self.buffer)),
                public_id: None,
                system_id: None,
            });
            self.state = State::Data;
        } else {
            // Ignore public/system identifiers for now
            // Simplified: just eat until >
            self.advance();
            return;
        }
        self.advance();
    }

    // ============================================================
    // Helpers
    // ============================================================

    fn emit_start_tag(&mut self) {
        self.emit(Token::StartTag {
            name: std::mem::take(&mut self.current_tag_name),
            attributes: std::mem::take(&mut self.current_attrs),
            self_closing: false,
        });
    }

    fn add_attribute(&mut self) {
        if !self.current_attr_name.is_empty() {
            self.current_attrs.push(Attribute {
                name: std::mem::take(&mut self.current_attr_name),
                value: std::mem::take(&mut self.current_attr_value),
            });
        }
    }

    fn add_attribute_with_value(&mut self, value: &str) {
        if !self.current_attr_name.is_empty() {
            self.current_attrs.push(Attribute {
                name: std::mem::take(&mut self.current_attr_name),
                value: value.to_string(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_simple() {
        let html = "<p>Hello</p>";
        let tokens = Tokenizer::tokenize(html);
        
        assert_eq!(tokens.len(), 4); // StartTag(p), Text(Hello), EndTag(p), EOF
        assert!(matches!(&tokens[0], Token::StartTag { name, .. } if name == "p"));
        assert!(matches!(&tokens[1], Token::Text { data } if data == "Hello"));
        assert!(matches!(&tokens[2], Token::EndTag { name } if name == "p"));
    }

    #[test]
    fn test_tokenize_attributes() {
        let html = r#"<a href="http://example.com" class="link">click</a>"#;
        let tokens = Tokenizer::tokenize(html);
        
        if let Token::StartTag { name, attributes, .. } = &tokens[0] {
            assert_eq!(name, "a");
            assert_eq!(attributes.len(), 2);
            assert_eq!(attributes[0].name, "href");
            assert_eq!(attributes[0].value, "http://example.com");
            assert_eq!(attributes[1].name, "class");
            assert_eq!(attributes[1].value, "link");
        } else {
            panic!("Expected StartTag");
        }
    }

    #[test]
    fn test_tokenize_doctype() {
        let html = "<!DOCTYPE html><html></html>";
        let tokens = Tokenizer::tokenize(html);
        
        assert!(matches!(&tokens[0], Token::Doctype { name, .. } if name.as_deref() == Some("html")));
    }

    #[test]
    fn test_tokenize_self_closing() {
        let html = "<br/><hr>";
        let tokens = Tokenizer::tokenize(html);
        
        assert!(matches!(&tokens[0], Token::StartTag { name, self_closing: true, .. } if name == "br"));
    }
}
