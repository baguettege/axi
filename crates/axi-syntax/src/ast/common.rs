use std::ops::Deref;
use crate::ast::expr::Expr;
use crate::ast::stmt::Stmt;

#[derive(Debug, Clone)]
pub struct Block(pub Vec<Stmt>);

impl Deref for Block {
    type Target = [Stmt];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone)]
pub enum Body {
    Expr(Expr),
    Block(Block),
}

#[derive(Debug, Clone)]
pub struct Ident(pub String);

impl From<&Ident> for String {
    fn from(ident: &Ident) -> Self {
        ident.0.clone()
    }
}

impl Deref for Ident {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone)]
pub enum Lit {
    Nil,
    Int(i64),
    Float(f64),
    Bool(bool),
    Char(char),
    Str(String),
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum BinOp {
    Mul,
    Div,
    Mod,

    Add,
    Sub,

    Lt,
    Le,
    Gt,
    Ge,

    Is,
    Eq,
    Ne,

    And,

    Or,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum UnOp {
    Not,
    Neg,
}
