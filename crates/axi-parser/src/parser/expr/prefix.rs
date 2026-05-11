use axi_syntax::{Expr, Token, UnOp, Unary};
use crate::parser::expr::{postfix, primary};
use crate::parser::stream::TokenStream;

pub(super) fn parse(stream: &mut TokenStream) -> crate::Result<Expr> {
    if let Some(op) = peek_unop(stream) {
        stream.advance()?;
        let expr = parse(stream)?;
        Ok(Unary { op, expr: expr.into() }.into())
    } else {
        let expr = primary::parse(stream)?;
        postfix::parse(stream, expr)
    }
}

fn peek_unop(stream: &TokenStream) -> Option<UnOp> {
    Some(match stream.peek().ok()? {
        Token::Not => UnOp::Not,
        Token::Minus => UnOp::Neg,

        _ => return None,
    })
}
