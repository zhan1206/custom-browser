// CSS Tokenizer - Complete implementation

#[derive(Debug, Clone, PartialEq)]
pub enum CSSToken {
    Ident(String), String(String), Number(f64), Percentage(f64),
    Dimension(f64, String), Hash(String),
    Colon, Semicolon, Comma,
    OpenCurly, CloseCurly, OpenParen, CloseParen,
    OpenBracket, CloseBracket,
    AtKeyword(String), Whitespace, Delim(char), EOF,
}

pub struct CSSTokenizer;

impl CSSTokenizer {
    pub fn tokenize(css: &str) -> Vec<CSSToken> {
        let chars: Vec<char> = css.chars().collect();
        let mut tokens = Vec::new();
        let mut i = 0;

        while i < chars.len() {
            let ch = chars[i];
            match ch {
                ' ' | '\t' | '\n' | '\r' => {
                    // Collapse whitespace
                    while i < chars.len() && chars[i].is_whitespace() { i += 1; }
                    tokens.push(CSSToken::Whitespace);
                    continue;
                }
                ':' => tokens.push(CSSToken::Colon),
                ';' => tokens.push(CSSToken::Semicolon),
                ',' => tokens.push(CSSToken::Comma),
                '{' => tokens.push(CSSToken::OpenCurly),
                '}' => tokens.push(CSSToken::CloseCurly),
                '(' => tokens.push(CSSToken::OpenParen),
                ')' => tokens.push(CSSToken::CloseParen),
                '[' => tokens.push(CSSToken::OpenBracket),
                ']' => tokens.push(CSSToken::CloseBracket),
                '"' | '\'' => {
                    let quote = ch;
                    i += 1;
                    let mut s = String::new();
                    while i < chars.len() && chars[i] != quote {
                        if chars[i] == '\\' && i + 1 < chars.len() { i += 1; }
                        s.push(chars[i]);
                        i += 1;
                    }
                    tokens.push(CSSToken::String(s));
                }
                '/' if i + 1 < chars.len() && chars[i + 1] == '*' => {
                    // Skip block comment
                    i += 2;
                    while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') { i += 1; }
                    i += 2;
                    continue;
                }
                '@' => {
                    i += 1;
                    let mut name = String::new();
                    while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '-') {
                        name.push(chars[i].to_ascii_lowercase());
                        i += 1;
                    }
                    tokens.push(CSSToken::AtKeyword(name));
                    continue;
                }
                '#' => {
                    i += 1;
                    let mut name = String::new();
                    while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '-' || chars[i] == '_') {
                        name.push(chars[i]);
                        i += 1;
                    }
                    tokens.push(CSSToken::Hash(name));
                    continue;
                }
                '.' => {
                    i += 1;
                    if i < chars.len() && chars[i].is_ascii_digit() {
                        // Number starting with dot
                        let mut num_str = String::from("0.");
                        while i < chars.len() && chars[i].is_ascii_digit() {
                            num_str.push(chars[i]); i += 1;
                        }
                        tokens.push(CSSToken::Number(num_str.parse().unwrap_or(0.0)));
                        continue;
                    }
                    tokens.push(CSSToken::Delim('.'));
                }
                c if c.is_ascii_digit() => {
                    let mut num_str = String::new();
                    while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                        num_str.push(chars[i]); i += 1;
                    }
                    let num: f64 = num_str.parse().unwrap_or(0.0);
                    if i < chars.len() && chars[i] == '%' {
                        i += 1;
                        tokens.push(CSSToken::Percentage(num));
                    } else if i < chars.len() && chars[i].is_alphabetic() {
                        let mut unit = String::new();
                        while i < chars.len() && chars[i].is_alphabetic() {
                            unit.push(chars[i].to_ascii_lowercase()); i += 1;
                        }
                        tokens.push(CSSToken::Dimension(num, unit));
                    } else {
                        tokens.push(CSSToken::Number(num));
                    }
                    continue;
                }
                c if c.is_alphabetic() || c == '-' || c == '_' => {
                    let mut ident = String::new();
                    while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '-' || chars[i] == '_') {
                        ident.push(chars[i].to_ascii_lowercase()); i += 1;
                    }
                    tokens.push(CSSToken::Ident(ident));
                    continue;
                }
                _ => tokens.push(CSSToken::Delim(ch)),
            }
            i += 1;
        }
        tokens.push(CSSToken::EOF);
        tokens
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_simple_rule() {
        let tokens = CSSTokenizer::tokenize("div { color: red; }");
        assert!(tokens.iter().any(|t| matches!(t, CSSToken::Ident(s) if s == "div")));
        assert!(tokens.iter().any(|t| matches!(t, CSSToken::Ident(s) if s == "color")));
        assert!(tokens.iter().any(|t| matches!(t, CSSToken::Ident(s) if s == "red")));
    }

    #[test]
    fn test_tokenize_number_with_unit() {
        let tokens = CSSTokenizer::tokenize("width: 100px;");
        assert!(tokens.iter().any(|t| matches!(t, CSSToken::Dimension(100.0, u) if u == "px")));
    }

    #[test]
    fn test_tokenize_percentage() {
        let tokens = CSSTokenizer::tokenize("width: 50%;");
        assert!(tokens.iter().any(|t| matches!(t, CSSToken::Percentage(50.0))));
    }

    #[test]
    fn test_tokenize_hex_color() {
        let tokens = CSSTokenizer::tokenize("color: #ff0000;");
        assert!(tokens.iter().any(|t| matches!(t, CSSToken::Hash(s) if s == "ff0000")));
    }

    #[test]
    fn test_skip_comment() {
        let tokens = CSSTokenizer::tokenize("/* comment */ div { }");
        assert!(tokens.iter().any(|t| matches!(t, CSSToken::Ident(s) if s == "div")));
    }
}
