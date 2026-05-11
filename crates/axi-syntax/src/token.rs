use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // literals
    Nil,
    Int(i64),
    Float(f64),
    Bool(bool),
    Char(char),
    Str(String),

    // identifier
    Ident(String),

    // arithmetic
    Star,
    Slash,
    Percent,
    Plus,
    Minus,

    // comparison
    Is,
    EqEq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,

    // logical / unary / postfix
    Not,
    And,
    Or,
    Question,

    // assignment
    Assign,

    // delimiters
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBrack,
    RBrack,

    // punctuation
    Comma,
    Colon,
    Semicolon,
    Dot,
    Pipe,
    Arrow,
    Underscore,

    // definitions
    Fn,
    Module,
    Struct,
    Import,
    As,

    // bindings
    Let,

    // control flow (selection)
    If,
    Else,
    Switch,

    // control flow (iteration)
    While,
    For,
    In,

    // control flow (loop control)
    Break,
    Continue,

    // control flow (jump)
    Return,
    Raise,

    // error handling
    Try,
    Catch,
    Finally,
}

impl Display for Token {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Nil => write!(f, "nil"),
            Self::Int(n) => write!(f, "{n}"),
            Self::Float(n) => write!(f, "{n}"),
            Self::Bool(b) => write!(f, "{b}"),
            Self::Char(c) => write!(f, "'{c}'"),
            Self::Str(s) => write!(f, "\"{s}\""),
            
            Self::Ident(i) => write!(f, "{i}"),

            Self::Star => write!(f, "*"),
            Self::Slash => write!(f, "/"),
            Self::Percent => write!(f, "%"),
            Self::Plus => write!(f, "+"),
            Self::Minus => write!(f, "-"),

            Self::Is => write!(f, "is"),
            Self::EqEq => write!(f, "=="),
            Self::Ne => write!(f, "!="),
            Self::Lt => write!(f, "<"),
            Self::Le => write!(f, "<="),
            Self::Gt => write!(f, ">"),
            Self::Ge => write!(f, ">="),

            Self::Not => write!(f, "not"),
            Self::And => write!(f, "and"),
            Self::Or => write!(f, "or"),
            Self::Question => write!(f, ""),

            Self::Assign => write!(f, "="),

            Self::LParen => write!(f, "("),
            Self::RParen => write!(f, ")"),
            Self::LBrace => write!(f, "{{"),
            Self::RBrace => write!(f, "}}"),
            Self::LBrack => write!(f, "["),
            Self::RBrack => write!(f, "]"),

            Self::Comma => write!(f, ","),
            Self::Colon => write!(f, ":"),
            Self::Semicolon => write!(f, ";"),
            Self::Dot => write!(f, "."),
            Self::Pipe => write!(f, "|"),
            Self::Arrow => write!(f, "=>"),
            Self::Underscore => write!(f, "_"),

            Self::Fn => write!(f, "fn"),
            Self::Module => write!(f, "module"),
            Self::Struct => write!(f, "struct"),
            Self::Import => write!(f, "import"),
            Self::As => write!(f, "as"),

            Self::Let => write!(f, "let"),

            Self::If => write!(f, "if"),
            Self::Else => write!(f, "else"),
            Self::Switch => write!(f, "switch"),

            Self::While => write!(f, "while"),
            Self::For => write!(f, "for"),
            Self::In => write!(f, "in"),

            Self::Break => write!(f, "break"),
            Self::Continue => write!(f, "continue"),

            Self::Return => write!(f, "return"),
            Self::Raise => write!(f, "raise"),

            Self::Try => write!(f, "try"),
            Self::Catch => write!(f, "catch"),
            Self::Finally => write!(f, "finally"),
        }
    }
}
