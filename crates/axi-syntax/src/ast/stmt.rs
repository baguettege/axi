use crate::ast::common::{Ident, Block, Body};
use crate::ast::expr::Expr;
use crate::ast::macros::impl_from;

#[derive(Debug, Clone)]
pub enum Stmt {
    Expr(Expr),

    // definitions
    FnDef(FnDef),
    Module(Module),
    StructDef(StructDef),
    Import(Import),

    // bindings
    Let(Let),
    Assign(Assign),

    // control flow (selection)
    If(If),
    Switch(Switch),

    // control flow (iteration)
    While(While),
    For(For),

    // control flow (loop control)
    Break,
    Continue,

    // control flow (jump)
    Return(Return),
    Raise(Raise),

    // error handling
    Try(Try),
}

#[derive(Debug, Clone)]
pub struct FnDef {
    pub ident: Ident,
    pub params: Vec<Ident>,
    pub body: Block,
}

#[derive(Debug, Clone)]
pub struct Module {
    pub ident: Ident,
    pub body: Block,
}

#[derive(Debug, Clone)]
pub struct StructDef {
    pub ident: Ident,
    pub fields: Vec<Ident>,
    pub methods: Vec<FnDef>,
}

#[derive(Debug, Clone)]
pub struct Import {
    pub path: Vec<Ident>,
    pub alias: Option<Ident>,
}

#[derive(Debug, Clone)]
pub struct Let {
    pub ident: Ident,
    pub init: Expr,
}

#[derive(Debug, Clone)]
pub struct Assign {
    pub target: Expr,
    pub value: Expr,
}

#[derive(Debug, Clone)]
pub struct If {
    pub cond: Expr,
    pub then_branch: Block,
    pub else_branch: Option<ElseBranch>,
}

#[derive(Debug, Clone)]
pub enum ElseBranch {
    If(Box<If>),
    Else(Block),
}

#[derive(Debug, Clone)]
pub struct Switch {
    pub on: Expr,
    pub cases: Vec<Case>,
    pub wildcard: Option<Body>,
}

#[derive(Debug, Clone)]
pub struct Case {
    pub value: Expr,
    pub body: Body,
}

#[derive(Debug, Clone)]
pub struct While {
    pub cond: Expr,
    pub body: Block,
}

#[derive(Debug, Clone)]
pub struct For {
    pub binding: Ident,
    pub iter: Expr,
    pub body: Block,
}

#[derive(Debug, Clone)]
pub struct Return {
    pub value: Expr,
}

#[derive(Debug, Clone)]
pub struct Raise {
    pub error: Expr,
}

#[derive(Debug, Clone)]
pub struct Try {
    pub body: Block,
    pub catch: Catch,
    pub finally: Option<Block>,
}

#[derive(Debug, Clone)]
pub struct Catch {
    pub binding: Ident,
    pub body: Block,
}

impl_from!(
    Stmt =>

    Expr,

    FnDef,
    Module,
    StructDef,
    Import,

    Let,
    Assign,

    If,
    Switch,

    While,
    For,

    Return,
    Raise,

    Try,
);
