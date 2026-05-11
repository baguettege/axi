use axi_syntax::{Program, Stmt, Token};
use crate::parser::stream::{Parse, TokenStream};
use crate::Result;

mod stream;
mod lit;
mod expr;
mod stmt;
mod common;

impl Parse for Program {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        let mut stmts = Vec::new();

        while !stream.is_at_end() {
            stmts.push(stream.parse::<Stmt>()?);
        }

        Ok(Self(stmts))
    }
}

pub fn parse(tokens: &[Token]) -> Result<Program> {
    TokenStream::new(tokens).parse::<Program>()
}

