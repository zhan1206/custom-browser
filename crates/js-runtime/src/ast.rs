// AST (Abstract Syntax Tree) - JavaScript Parser
// Supports: literals, expressions, arithmetic, strings, objects, arrays

#[derive(Debug, Clone, PartialEq)]
pub enum ASTNode {
    Program(Vec<ASTNode>),
    ExpressionStatement(Box<ASTNode>),
    VariableDeclaration { kind: VarKind, declarations: Vec<(String, Option<Box<ASTNode>>)> },
    FunctionDeclaration { name: String, params: Vec<String>, body: Vec<ASTNode> },
    ReturnStatement(Option<Box<ASTNode>>),
    IfStatement { test: Box<ASTNode>, consequent: Vec<ASTNode>, alternate: Option<Vec<ASTNode>> },
    WhileStatement { test: Box<ASTNode>, body: Vec<ASTNode> },
    BlockStatement(Vec<ASTNode>),
    Literal(Literal),
    Identifier(String),
    BinaryExpression { operator: BinaryOp, left: Box<ASTNode>, right: Box<ASTNode> },
    UnaryExpression { operator: UnaryOp, argument: Box<ASTNode> },
    CallExpression { callee: Box<ASTNode>, arguments: Vec<ASTNode> },
    MemberExpression { object: Box<ASTNode>, property: String, computed: bool },
    AssignmentExpression { operator: AssignOp, left: Box<ASTNode>, right: Box<ASTNode> },
    ObjectExpression(Vec<(String, ASTNode)>),
    ArrayExpression(Vec<ASTNode>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarKind { Var, Let, Const }

#[derive(Debug, Clone, PartialEq)]
pub enum Literal { Number(f64), String(String), Boolean(bool), Null, Undefined }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add, Sub, Mul, Div, Mod,
    Eq, NotEq, StrictEq, StrictNotEq,
    Lt, Gt, LtEq, GtEq,
    And, Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp { Not, Negate, TypeOf }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignOp { Assign, AddAssign, SubAssign }

/// Recursive descent parser for JavaScript expressions
pub struct Parser;

impl Parser {
    pub fn new() -> Self { Parser }

    pub fn parse(&mut self, source: &str) -> Result<ASTNode, String> {
        let source = source.trim();
        if source.is_empty() { return Err("Empty input".into()); }

        // Check balanced braces/parens
        if source.matches('{').count() != source.matches('}').count() { return Err("Mismatched braces".into()); }
        if source.matches('(').count() != source.matches(')').count() { return Err("Mismatched parentheses".into()); }
        if source.matches('[').count() != source.matches(']').count() { return Err("Mismatched brackets".into()); }

        // Try parsing as an expression
        let expr = self.parse_expression(source)?;
        Ok(ASTNode::Program(vec![ASTNode::ExpressionStatement(Box::new(expr))]))
    }

    fn parse_expression(&self, source: &str) -> Result<ASTNode, String> {
        let source = source.trim();

        // String literal
        if (source.starts_with('"') && source.ends_with('"')) || (source.starts_with('\'') && source.ends_with('\'')) {
            let inner = &source[1..source.len()-1];
            return Ok(ASTNode::Literal(Literal::String(inner.to_string())));
        }

        // Boolean/null/undefined
        if source == "true" { return Ok(ASTNode::Literal(Literal::Boolean(true))); }
        if source == "false" { return Ok(ASTNode::Literal(Literal::Boolean(false))); }
        if source == "null" { return Ok(ASTNode::Literal(Literal::Null)); }
        if source == "undefined" { return Ok(ASTNode::Literal(Literal::Undefined)); }

        // Object literal: {key: value, ...}
        if source.starts_with('{') && source.ends_with('}') {
            return self.parse_object(&source[1..source.len()-1]);
        }

        // Array literal: [elem, elem, ...]
        if source.starts_with('[') && source.ends_with(']') {
            return self.parse_array(&source[1..source.len()-1]);
        }

        // Function call: name(args)
        if let Some(paren) = source.find('(') {
            if paren > 0 && source.ends_with(')') {
                let name = source[..paren].trim();
                let args_str = &source[paren+1..source.len()-1].trim();
                let callee = ASTNode::Identifier(name.to_string());
                let args = if args_str.is_empty() { vec![] }
                    else { self.parse_arguments(args_str)? };
                return Ok(ASTNode::CallExpression { callee: Box::new(callee), arguments: args });
            }
        }

        // Binary expression: look for operators (lowest precedence first)
        let operators = ["===", "!==", "==", "!=", "<=", ">=", "<", ">", "+", "-", "*", "/", "%"];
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
                _ => BinaryOp::Add,
            };
            return Ok(ASTNode::BinaryExpression { operator, left: Box::new(left), right: Box::new(right) });
        }

        // Unary: -expr or !expr
        if source.starts_with('-') {
            let arg = self.parse_expression(&source[1..])?;
            return Ok(ASTNode::UnaryExpression { operator: UnaryOp::Negate, argument: Box::new(arg) });
        }
        if source.starts_with('!') {
            let arg = self.parse_expression(&source[1..])?;
            return Ok(ASTNode::UnaryExpression { operator: UnaryOp::Not, argument: Box::new(arg) });
        }

        // Number literal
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

    fn parse_arguments(&self, args_str: &str) -> Result<Vec<ASTNode>, String> {
        let mut args = Vec::new();
        for part in split_top_level(args_str, ',') {
            args.push(self.parse_expression(part.trim())?);
        }
        Ok(args)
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

impl Default for Parser {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_number() {
        let mut p = Parser::new();
        let ast = p.parse("42").unwrap();
        assert!(matches!(ast, ASTNode::Program(_)));
    }

    #[test]
    fn test_parse_string() {
        let mut p = Parser::new();
        let ast = p.parse("'hello'").unwrap();
        assert!(matches!(ast, ASTNode::Program(_)));
    }

    #[test]
    fn test_parse_addition() {
        let mut p = Parser::new();
        let ast = p.parse("1 + 2").unwrap();
        assert!(matches!(ast, ASTNode::Program(_)));
    }

    #[test]
    fn test_parse_object() {
        let mut p = Parser::new();
        let ast = p.parse("{a: 1, b: 2}").unwrap();
        assert!(matches!(ast, ASTNode::Program(_)));
    }

    #[test]
    fn test_parse_array() {
        let mut p = Parser::new();
        let ast = p.parse("[1, 2, 3]").unwrap();
        assert!(matches!(ast, ASTNode::Program(_)));
    }

    #[test]
    fn test_parse_comparison() {
        let mut p = Parser::new();
        let ast = p.parse("x === 5").unwrap();
        assert!(matches!(ast, ASTNode::Program(_)));
    }
}
