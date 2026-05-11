mod common;
mod expr;
mod stmt;
mod macros;

pub use common::*;
pub use expr::*;
pub use stmt::*;

#[derive(Debug, Clone)]
pub struct Program(pub Vec<Stmt>);
