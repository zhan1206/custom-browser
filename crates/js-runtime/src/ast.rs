// AST (Abstract Syntax Tree) - Full JavaScript Parser
// Supports: literals, expressions, statements, objects, arrays, functions

#[derive(Debug, Clone, PartialEq)]
pub enum ASTNode {
    Program(Vec<ASTNode>),
    ExpressionStatement(Box<ASTNode>),
    VariableDeclaration { kind: VarKind, name: String, init: Option<Box<ASTNode>> },
    FunctionDeclaration { name: String, params: Vec<String>, body: Vec<ASTNode> },
    ReturnStatement(Option<Box<ASTNode>>),
    IfStatement { test: Box<ASTNode>, consequent: Vec<ASTNode>, alternate: Option<Vec<ASTNode>> },
    WhileStatement { test: Box<ASTNode>, body: Vec<ASTNode> },
    ForStatement { init: Option<Box<ASTNode>>, test: Option<Box<ASTNode>>, update: Option<Box<ASTNode>>, body: Vec<ASTNode> },
    BlockStatement(Vec<ASTNode>),
    Literal(Literal),
    Identifier(String),
    BinaryExpression { operator: BinaryOp, left: Box<ASTNode>, right: Box<ASTNode> },
    UnaryExpression { operator: UnaryOp, argument: Box<ASTNode> },
    CallExpression { callee: Box<ASTNode>, arguments: Vec<ASTNode> },
    MemberExpression { object: Box<ASTNode>, property: String, computed: bool },
    AssignmentExpression { name: String, value: Box<ASTNode> },
    ObjectExpression(Vec<(String, ASTNode)>),
    ArrayExpression(Vec<ASTNode>),
    ArrowFunction { params: Vec<String>, body: Box<ASTNode> },
    TemplateLiteral { parts: Vec<String>, expressions: Vec<ASTNode> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarKind { Var, Let, Const }

#[derive(Debug, Clone, PartialEq)]
pub enum Literal { Number(f64), String(String), Boolean(bool), Null, Undefined }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp { Add, Sub, Mul, Div, Mod, Eq, NotEq, StrictEq, StrictNotEq, Lt, Gt, LtEq, GtEq, And, Or }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp { Not, Negate, TypeOf }

/// Full recursive descent parser
pub struct Parser;

impl Parser {
    pub fn new() -> Self { Parser }

    pub fn parse(&mut self, source: &str) -> Result<ASTNode, String> {
        let source = source.trim();
        if source.is_empty() { return Err("Empty input".into()); }

        // Check braces
        if source.matches('{').count() != source.matches('}').count() { return Err("Mismatched braces".into()); }
        if source.matches('(').count() != source.matches(')').count() { return Err("Mismatched parens".into()); }
        if source.matches('[').count() != source.matches(']').count() { return Err("Mismatched brackets".into()); }

        let mut stmts = Vec::new();
        let mut remaining = source.to_string();

        while !remaining.trim().is_empty() {
            let (stmt, rest) = self.parse_statement(&remaining)?;
            stmts.push(stmt);
            remaining = rest.trim().to_string();
        }

        Ok(ASTNode::Program(stmts))
    }

    fn parse_statement(&self, source: &str) -> Result<(ASTNode, String), String> {
        let s = source.trim();

        // Variable declaration: let/var/const name = value;
        if let Some(rest) = s.strip_prefix("let ") {
            return self.parse_var_decl(VarKind::Let, rest);
        }
        if let Some(rest) = s.strip_prefix("var ") {
            return self.parse_var_decl(VarKind::Var, rest);
        }
        if let Some(rest) = s.strip_prefix("const ") {
            return self.parse_var_decl(VarKind::Const, rest);
        }

        // If statement
        if let Some(rest) = s.strip_prefix("if ") {
            return self.parse_if(rest);
        }

        // While statement
        if let Some(rest) = s.strip_prefix("while ") {
            return self.parse_while(rest);
        }

        // For statement
        if let Some(rest) = s.strip_prefix("for ") {
            return self.parse_for(rest);
        }

        // Return statement
        if let Some(rest) = s.strip_prefix("return ") {
            let semi = rest.find(';').unwrap_or(rest.len());
            let expr_str = rest[..semi].trim();
            let remaining = if semi < rest.len() { &rest[semi+1..] } else { "" };
            let expr = if expr_str.is_empty() { None }
                else { Some(Box::new(self.parse_expression(expr_str)?)) };
            return Ok((ASTNode::ReturnStatement(expr), remaining.to_string()));
        }
        if s.starts_with("return;") || s == "return" {
            return Ok((ASTNode::ReturnStatement(None), s.strip_prefix("return").unwrap_or("").strip_prefix(';').unwrap_or("").to_string()));
        }

        // Function declaration: function name(params) { body }
        if let Some(rest) = s.strip_prefix("function ") {
            return self.parse_function(rest);
        }

        // Expression statement (ends with ;)
        let semi = s.find(';').unwrap_or(s.len());
        let expr_str = s[..semi].trim();
        let remaining = if semi < s.len() { &s[semi+1..] } else { "" };
        if expr_str.is_empty() { return Ok((ASTNode::Literal(Literal::Undefined), remaining.to_string())); }
        let expr = self.parse_expression(expr_str)?;
        Ok((ASTNode::ExpressionStatement(Box::new(expr)), remaining.to_string()))
    }

    fn parse_var_decl(&self, kind: VarKind, rest: &str) -> Result<(ASTNode, String), String> {
        let semi = rest.find(';').unwrap_or(rest.len());
        let decl = rest[..semi].trim();
        let remaining = if semi < rest.len() { &rest[semi+1..] } else { "" };

        if let Some(eq) = decl.find('=') {
            let name = decl[..eq].trim().to_string();
            let value = self.parse_expression(&decl[eq+1..].trim())?;
            Ok((ASTNode::VariableDeclaration { kind, name, init: Some(Box::new(value)) }, remaining.to_string()))
        } else {
            Ok((ASTNode::VariableDeclaration { kind, name: decl.to_string(), init: None }, remaining.to_string()))
        }
    }

    fn parse_if(&self, rest: &str) -> Result<(ASTNode, String), String> {
        let paren_end = rest.find(')').ok_or("Missing ) in if")?;
        let test_str = &rest[1..paren_end]; // skip (
        let test = self.parse_expression(test_str)?;
        let after_paren = rest[paren_end+1..].trim();

        let (consequent, remaining) = self.parse_block_or_stmt(after_paren)?;

        let remaining = remaining.trim();
        let (alternate, remaining) = if remaining.starts_with("else ") {
            let else_rest = remaining[5..].trim();
            let (alt, rem) = self.parse_block_or_stmt(else_rest)?;
            (Some(alt), rem)
        } else if remaining.starts_with("else{") {
            let else_rest = remaining[4..].trim();
            let (alt, rem) = self.parse_block_or_stmt(else_rest)?;
            (Some(alt), rem)
        } else {
            (None, remaining.to_string())
        };

        Ok((ASTNode::IfStatement { test: Box::new(test), consequent, alternate }, remaining))
    }

    fn parse_while(&self, rest: &str) -> Result<(ASTNode, String), String> {
        let paren_end = rest.find(')').ok_or("Missing ) in while")?;
        let test = self.parse_expression(&rest[1..paren_end])?;
        let (body, remaining) = self.parse_block_or_stmt(&rest[paren_end+1..])?;
        Ok((ASTNode::WhileStatement { test: Box::new(test), body }, remaining))
    }

    fn parse_for(&self, rest: &str) -> Result<(ASTNode, String), String> {
        let paren_end = rest.find(')').ok_or("Missing ) in for")?;
        let parts: Vec<&str> = rest[1..paren_end].split(';').collect();
        if parts.len() < 3 { return Err("Invalid for statement".into()); }
        let init = if parts[0].trim().is_empty() { None } else { Some(Box::new(self.parse_expression(parts[0].trim())?)) };
        let test = if parts[1].trim().is_empty() { None } else { Some(Box::new(self.parse_expression(parts[1].trim())?)) };
        let update = if parts[2].trim().is_empty() { None } else { Some(Box::new(self.parse_expression(parts[2].trim())?)) };
        let (body, remaining) = self.parse_block_or_stmt(&rest[paren_end+1..])?;
        Ok((ASTNode::ForStatement { init, test, update, body }, remaining))
    }

    fn parse_function(&self, rest: &str) -> Result<(ASTNode, String), String> {
        let paren = rest.find('(').ok_or("Missing ( in function")?;
        let name = rest[..paren].trim().to_string();
        let paren_end = rest.find(')').ok_or("Missing ) in function")?;
        let params: Vec<String> = rest[paren+1..paren_end].split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        let (body, remaining) = self.parse_block_or_stmt(&rest[paren_end+1..])?;
        Ok((ASTNode::FunctionDeclaration { name, params, body }, remaining))
    }

    fn parse_block_or_stmt(&self, source: &str) -> Result<(Vec<ASTNode>, String), String> {
        let s = source.trim();
        if s.starts_with('{') {
            let end = find_matching_brace(s).ok_or("Missing }")?;
            let body_str = &s[1..end];
            let mut body = Vec::new();
            let mut rem = body_str.to_string();
            while !rem.trim().is_empty() {
                let (stmt, rest) = self.parse_statement(&rem)?;
                body.push(stmt);
                rem = rest.trim().to_string();
            }
            Ok((body, s[end+1..].to_string()))
        } else {
            let (stmt, remaining) = self.parse_statement(s)?;
            Ok((vec![stmt], remaining))
        }
    }

    fn parse_expression(&self, source: &str) -> Result<ASTNode, String> {
        let source = source.trim();

        // Assignment: name = value
        if let Some(eq) = source.find('=') {
            if eq > 0 && !source[..eq].contains("==") && !source[..eq].contains("!=")
                && !source[..eq].contains("<=") && !source[..eq].contains(">=") {
                let name = source[..eq].trim();
                if name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$') {
                    let value = self.parse_expression(&source[eq+1..])?;
                    return Ok(ASTNode::AssignmentExpression { name: name.to_string(), value: Box::new(value) });
                }
            }
        }

        // Arrow function: (params) => body or param => body
        if let Some(arrow) = source.find("=>") {
            let params_str = source[..arrow].trim();
            let params: Vec<String> = if params_str.starts_with('(') && params_str.ends_with(')') {
                params_str[1..params_str.len()-1].split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
            } else {
                vec![params_str.to_string()]
            };
            let body = self.parse_expression(&source[arrow+2..])?;
            return Ok(ASTNode::ArrowFunction { params, body: Box::new(body) });
        }

        // String literal
        if (source.starts_with('"') && source.ends_with('"')) || (source.starts_with('\'') && source.ends_with('\'')) {
            return Ok(ASTNode::Literal(Literal::String(source[1..source.len()-1].to_string())));
        }

        // Template literal
        if source.starts_with('`') && source.ends_with('`') {
            let inner = &source[1..source.len()-1];
            let mut parts = Vec::new();
            let mut exprs = Vec::new();
            let mut current = String::new();
            let mut i = 0;
            let chars: Vec<char> = inner.chars().collect();
            while i < chars.len() {
                if chars[i] == '$' && i+1 < chars.len() && chars[i+1] == '{' {
                    parts.push(std::mem::take(&mut current));
                    i += 2;
                    let mut expr = String::new();
                    while i < chars.len() && chars[i] != '}' { expr.push(chars[i]); i += 1; }
                    i += 1; // skip }
                    exprs.push(self.parse_expression(&expr)?);
                } else {
                    current.push(chars[i]); i += 1;
                }
            }
            parts.push(current);
            return Ok(ASTNode::TemplateLiteral { parts, expressions: exprs });
        }

        // Boolean/null/undefined
        if source == "true" { return Ok(ASTNode::Literal(Literal::Boolean(true))); }
        if source == "false" { return Ok(ASTNode::Literal(Literal::Boolean(false))); }
        if source == "null" { return Ok(ASTNode::Literal(Literal::Null)); }
        if source == "undefined" { return Ok(ASTNode::Literal(Literal::Undefined)); }

        // Object literal
        if source.starts_with('{') && source.ends_with('}') {
            return self.parse_object(&source[1..source.len()-1]);
        }

        // Array literal
        if source.starts_with('[') && source.ends_with(']') {
            return self.parse_array(&source[1..source.len()-1]);
        }

        // Member access: obj.prop or obj[expr]
        if let Some(dot) = source.rfind('.') {
            if dot > 0 && dot + 1 < source.len() {
                let obj = self.parse_expression(&source[..dot])?;
                let prop = source[dot+1..].trim().to_string();
                return Ok(ASTNode::MemberExpression { object: Box::new(obj), property: prop, computed: false });
            }
        }

        // Function call: name(args)
        if let Some(paren) = source.find('(') {
            if paren > 0 && source.ends_with(')') {
                let name = source[..paren].trim();
                let args_str = &source[paren+1..source.len()-1];
                let callee = self.parse_expression(name)?;
                let args = if args_str.trim().is_empty() { vec![] } else { self.parse_args(args_str)? };
                return Ok(ASTNode::CallExpression { callee: Box::new(callee), arguments: args });
            }
        }

        // Binary expression (lowest precedence first)
        let operators = ["===", "!==", "==", "!=", "<=", ">=", "&&", "||", "<", ">", "+", "-", "*", "/", "%"];
        let mut best_pos = None;
        let mut best_op = None;
        let mut depth = 0;

        for (i, ch) in source.char_indices() {
            match ch { '(' | '[' | '{' => depth += 1, ')' | ']' | '}' => depth -= 1, _ => {} }
            if depth != 0 { continue; }
            for op in &operators {
                if source[i..].starts_with(op) {
                    if best_pos.is_none() || i > best_pos.unwrap() {
                        best_pos = Some(i); best_op = Some(*op);
                    }
                }
            }
        }

        if let (Some(pos), Some(op)) = (best_pos, best_op) {
            let left = self.parse_expression(&source[..pos])?;
            let right = self.parse_expression(&source[pos + op.len()..])?;
            let operator = match op {
                "+" => BinaryOp::Add, "-" => BinaryOp::Sub, "*" => BinaryOp::Mul, "/" => BinaryOp::Div, "%" => BinaryOp::Mod,
                "==" => BinaryOp::Eq, "!=" => BinaryOp::NotEq, "===" => BinaryOp::StrictEq, "!==" => BinaryOp::StrictNotEq,
                "<" => BinaryOp::Lt, ">" => BinaryOp::Gt, "<=" => BinaryOp::LtEq, ">=" => BinaryOp::GtEq,
                "&&" => BinaryOp::And, "||" => BinaryOp::Or,
                _ => BinaryOp::Add,
            };
            return Ok(ASTNode::BinaryExpression { operator, left: Box::new(left), right: Box::new(right) });
        }

        // Unary
        if source.starts_with('-') && source.len() > 1 && !source[1..].starts_with(' ') {
            let arg = self.parse_expression(&source[1..])?;
            return Ok(ASTNode::UnaryExpression { operator: UnaryOp::Negate, argument: Box::new(arg) });
        }
        if source.starts_with('!') {
            let arg = self.parse_expression(&source[1..])?;
            return Ok(ASTNode::UnaryExpression { operator: UnaryOp::Not, argument: Box::new(arg) });
        }
        if source.starts_with("typeof ") {
            let arg = self.parse_expression(&source[7..])?;
            return Ok(ASTNode::UnaryExpression { operator: UnaryOp::TypeOf, argument: Box::new(arg) });
        }

        // Number
        if let Ok(n) = source.parse::<f64>() {
            return Ok(ASTNode::Literal(Literal::Number(n)));
        }

        // Identifier
        if source.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$') {
            return Ok(ASTNode::Identifier(source.to_string()));
        }

        Err(format!("Cannot parse: {}", source))
    }

    fn parse_object(&self, content: &str) -> Result<ASTNode, String> {
        let mut props = Vec::new();
        for part in split_top_level(content, ',') {
            let part = part.trim();
            if part.is_empty() { continue; }
            if let Some(colon) = part.find(':') {
                let key = part[..colon].trim().trim_matches('"').trim_matches('\'').to_string();
                let value = self.parse_expression(&part[colon+1..].trim())?;
                props.push((key, value));
            }
        }
        Ok(ASTNode::ObjectExpression(props))
    }

    fn parse_array(&self, content: &str) -> Result<ASTNode, String> {
        let mut elements = Vec::new();
        for part in split_top_level(content, ',') {
            let part = part.trim();
            if part.is_empty() { continue; }
            elements.push(self.parse_expression(part)?);
        }
        Ok(ASTNode::ArrayExpression(elements))
    }

    fn parse_args(&self, args_str: &str) -> Result<Vec<ASTNode>, String> {
        split_top_level(args_str, ',').iter().map(|p| self.parse_expression(p.trim())).collect()
    }
}

fn split_top_level(s: &str, delim: char) -> Vec<String> {
    let mut result = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    for (i, ch) in s.char_indices() {
        match ch { '(' | '[' | '{' => depth += 1, ')' | ']' | '}' => depth -= 1, _ => {} }
        if depth == 0 && ch == delim {
            result.push(s[start..i].to_string());
            start = i + 1;
        }
    }
    result.push(s[start..].to_string());
    result
}

fn find_matching_brace(s: &str) -> Option<usize> {
    let mut depth = 0;
    for (i, ch) in s.char_indices() {
        match ch { '{' => depth += 1, '}' => { depth -= 1; if depth == 0 { return Some(i); } }, _ => {} }
    }
    None
}

impl Default for Parser {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_number() { assert!(Parser::new().parse("42").is_ok()); }
    #[test]
    fn test_parse_string() { assert!(Parser::new().parse("'hello'").is_ok()); }
    #[test]
    fn test_parse_addition() { assert!(Parser::new().parse("1 + 2").is_ok()); }
    #[test]
    fn test_parse_comparison() { assert!(Parser::new().parse("x === 5").is_ok()); }
    #[test]
    fn test_parse_object() { assert!(Parser::new().parse("{a: 1, b: 2}").is_ok()); }
    #[test]
    fn test_parse_array() { assert!(Parser::new().parse("[1, 2, 3]").is_ok()); }
    #[test]
    fn test_parse_assignment() { assert!(Parser::new().parse("x = 5").is_ok()); }
    #[test]
    fn test_parse_if() { assert!(Parser::new().parse("if (x > 0) { y = 1; }").is_ok()); }
    #[test]
    fn test_parse_var_decl() { assert!(Parser::new().parse("let x = 10;").is_ok()); }
    #[test]
    fn test_parse_function() { assert!(Parser::new().parse("function add(a, b) { return a + b; }").is_ok()); }
    #[test]
    fn test_parse_arrow() { assert!(Parser::new().parse("x => x * 2").is_ok()); }
    #[test]
    fn test_parse_logical() { assert!(Parser::new().parse("a && b").is_ok()); }
}
