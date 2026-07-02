// ============================================================
// AST (Abstract Syntax Tree) - JS Parser
//
// Two-phase parsing strategy:
// 1. Pre-parse: Quick scan for syntax errors and function boundaries
// 2. Full parse: Complete AST generation for executed code
// ============================================================

/// AST node types
#[derive(Debug, Clone, PartialEq)]
pub enum ASTNode {
    Program(Vec<ASTNode>),
    // Statements
    ExpressionStatement(Box<ASTNode>),
    VariableDeclaration {
        kind: VarKind,
        declarations: Vec<(String, Option<Box<ASTNode>>)>,
    },
    FunctionDeclaration {
        name: String,
        params: Vec<String>,
        body: Vec<ASTNode>,
    },
    ReturnStatement(Option<Box<ASTNode>>),
    IfStatement {
        test: Box<ASTNode>,
        consequent: Vec<ASTNode>,
        alternate: Option<Vec<ASTNode>>,
    },
    WhileStatement {
        test: Box<ASTNode>,
        body: Vec<ASTNode>,
    },
    ForStatement {
        init: Option<Box<ASTNode>>,
        test: Option<Box<ASTNode>>,
        update: Option<Box<ASTNode>>,
        body: Vec<ASTNode>,
    },
    BlockStatement(Vec<ASTNode>),
    // Expressions
    Literal(Literal),
    Identifier(String),
    BinaryExpression {
        operator: BinaryOp,
        left: Box<ASTNode>,
        right: Box<ASTNode>,
    },
    UnaryExpression {
        operator: UnaryOp,
        argument: Box<ASTNode>,
    },
    CallExpression {
        callee: Box<ASTNode>,
        arguments: Vec<ASTNode>,
    },
    MemberExpression {
        object: Box<ASTNode>,
        property: String,
        computed: bool,
    },
    AssignmentExpression {
        operator: AssignOp,
        left: Box<ASTNode>,
        right: Box<ASTNode>,
    },
    ArrowFunctionExpression {
        params: Vec<String>,
        body: Box<ASTNode>,
    },
    ObjectExpression(Vec<(String, ASTNode)>),
    ArrayExpression(Vec<ASTNode>),
}

/// Variable declaration kind
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarKind {
    Var,
    Let,
    Const,
}

/// Literal values
#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Number(f64),
    String(String),
    Boolean(bool),
    Null,
    Undefined,
}

/// Binary operators
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add, Sub, Mul, Div, Mod,
    Eq, NotEq, StrictEq, StrictNotEq,
    Lt, Gt, LtEq, GtEq,
    And, Or,
    BitAnd, BitOr, BitXor,
    InstanceOf, In,
}

/// Unary operators
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Not, Negate, TypeOf, Delete, Void,
}

/// Assignment operators
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignOp {
    Assign,
    AddAssign, SubAssign, MulAssign, DivAssign,
}

/// JS Parser - converts source code to AST
pub struct Parser {
    /// Pre-parsed function cache
    pre_parse_cache: std::collections::HashMap<String, bool>,
}

impl Parser {
    pub fn new() -> Self {
        Parser {
            pre_parse_cache: std::collections::HashMap::new(),
        }
    }

    /// Parse JavaScript source into an AST
    /// Uses two-phase strategy: pre-parse then full parse
    pub fn parse(&mut self, source: &str) -> Result<ASTNode, String> {
        // Phase 1: Pre-parse (quick scan)
        self.pre_parse(source)?;

        // Phase 2: Full parse (generate AST)
        self.full_parse(source)
    }

    /// Quick pre-parse to check syntax and identify functions
    fn pre_parse(&mut self, source: &str) -> Result<(), String> {
        // Check for basic syntax validity
        let open_braces = source.matches('{').count();
        let close_braces = source.matches('}').count();
        if open_braces != close_braces {
            return Err("Mismatched braces".to_string());
        }

        let open_parens = source.matches('(').count();
        let close_parens = source.matches(')').count();
        if open_parens != close_parens {
            return Err("Mismatched parentheses".to_string());
        }

        let open_brackets = source.matches('[').count();
        let close_brackets = source.matches(']').count();
        if open_brackets != close_brackets {
            return Err("Mismatched brackets".to_string());
        }

        Ok(())
    }

    /// Full parse: generate complete AST
    fn full_parse(&self, source: &str) -> Result<ASTNode, String> {
        // TODO: Implement full JavaScript parser
        // This would use a recursive descent parser with:
        // - Expression parsing (operator precedence)
        // - Statement parsing
        // - Function/class parsing
        // - ES6+ features (arrow functions, destructuring, template literals, etc.)

        // For now, return a minimal AST for simple expressions
        let trimmed = source.trim();

        // Try to parse as a number
        if let Ok(n) = trimmed.parse::<f64>() {
            return Ok(ASTNode::Program(vec![
                ASTNode::ExpressionStatement(Box::new(
                    ASTNode::Literal(Literal::Number(n))
                ))
            ]));
        }

        // Try to parse as a string
        if (trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\''))
        {
            let s = &trimmed[1..trimmed.len()-1];
            return Ok(ASTNode::Program(vec![
                ASTNode::ExpressionStatement(Box::new(
                    ASTNode::Literal(Literal::String(s.to_string()))
                ))
            ]));
        }

        // Return as identifier expression for now
        Ok(ASTNode::Program(vec![
            ASTNode::ExpressionStatement(Box::new(
                ASTNode::Identifier(trimmed.to_string())
            ))
        ]))
    }
}

impl Default for Parser {
    fn default() -> Self {
        Self::new()
    }
}
