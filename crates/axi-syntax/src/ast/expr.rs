use crate::ast::common::{Ident, BinOp, Body, Lit, UnOp};
use crate::ast::macros::impl_from;

#[derive(Debug, Clone)]
pub enum Expr {
    // atoms
    Lit(Lit),
    Ident(Ident),

    // operators
    Binary(Binary),
    Unary(Unary),
    Ternary(Ternary),

    // postfix
    Call(Call),
    Member(Member),
    Index(Index),
    Propagate(Propagate),

    // data structures
    List(List),
    Map(Map),

    // functions
    Closure(Closure),
}

#[derive(Debug, Clone)]
pub struct Binary {
    pub lhs: Box<Expr>,
    pub op: BinOp,
    pub rhs: Box<Expr>,
}

#[derive(Debug, Clone)]
pub struct Unary {
    pub expr: Box<Expr>,
    pub op: UnOp,
}

#[derive(Debug, Clone)]
pub struct Ternary {
    pub cond: Box<Expr>,
    pub then_branch: Box<Expr>,
    pub else_branch: Box<Expr>,
}

#[derive(Debug, Clone)]
pub struct Call {
    pub callee: Box<Expr>,
    pub args: Vec<Expr>,
}

#[derive(Debug, Clone)]
pub struct Member {
    pub object: Box<Expr>,
    pub property: Ident,
}

#[derive(Debug, Clone)]
pub struct Index {
    pub object: Box<Expr>,
    pub key: Box<Expr>,
}

#[derive(Debug, Clone)]
pub struct Propagate {
    pub expr: Box<Expr>,
}

#[derive(Debug, Clone)]
pub struct List {
    pub elems: Vec<Expr>,
}

#[derive(Debug, Clone)]
pub struct Map {
    pub entries: Vec<(Expr, Expr)>,
}

#[derive(Debug, Clone)]
pub struct Closure {
    pub params: Vec<Ident>,
    pub body: Box<Body>,
}

impl_from!(
    Expr =>

    Lit,
    Ident,
    
    Binary,
    Unary,
    Ternary,
    
    Call,
    Member,
    Index,
    Propagate,
    
    List,
    Map,
    
    Closure,
);
