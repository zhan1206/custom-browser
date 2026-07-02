// CSS Tokenizer - Placeholder

/// CSS Token types
#[derive(Debug, Clone, PartialEq)]
pub enum CSSToken {
    Ident(String),
    String(String),
    Number(f64),
    Percentage(f64),
    Dimension(f64, String),
    Hash(String),
    Colon,
    Semicolon,
    Comma,
    OpenCurly,
    CloseCurly,
    OpenParen,
    CloseParen,
    OpenBracket,
    CloseBracket,
    AtKeyword(String),
    Whitespace,
    Delim(char),
    EOF,
}

/// CSS Tokenizer
pub struct CSSTokenizer;

impl CSSTokenizer {
    pub fn tokenize(_css: &str) -> Vec<CSSToken> {
        // TODO: Implement full CSS tokenization
        Vec::new()
    }
}
