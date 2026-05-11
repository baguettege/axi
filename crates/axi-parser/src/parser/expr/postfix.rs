use crate::parser::common::parse_delimited;
use crate::parser::stream::{Parse, TokenStream};
use crate::Result;
use axi_syntax::{Call, Expr, Ident, Index, Member, Propagate, Token};

pub(super) fn parse(stream: &mut TokenStream, mut expr: Expr) -> Result<Expr> {
    loop {
        expr = match stream.peek() {
            Ok(Token::LParen) => parse_call(stream, expr).map(Expr::from)?,
            Ok(Token::Dot) => parse_member(stream, expr).map(Expr::from)?,
            Ok(Token::LBrack) => parse_index(stream, expr).map(Expr::from)?,
            Ok(Token::Question) => parse_propagate(stream, expr).map(Expr::from)?,
            _ => return Ok(expr),
        };
    }
}

fn parse_call(stream: &mut TokenStream, callee: Expr) -> Result<Call> {
    let args = parse_delimited(stream, &Token::LParen, &Token::RParen, Expr::parse)?;
    Ok(Call { callee: callee.into(), args })
}

fn parse_member(stream: &mut TokenStream, object: Expr) -> Result<Member> {
    stream.expect(&Token::Dot)?;
    let property = stream.parse::<Ident>()?;
    Ok(Member { object: object.into(), property })
}

fn parse_index(stream: &mut TokenStream, object: Expr) -> Result<Index> {
    stream.expect(&Token::LBrack)?;
    let key = stream.parse::<Expr>()?;
    stream.expect(&Token::RBrack)?;

    Ok(Index { object: object.into(), key: key.into() })
}

fn parse_propagate(stream: &mut TokenStream, expr: Expr) -> Result<Propagate> {
    stream.expect(&Token::Question)?;
    Ok(Propagate { expr: expr.into() })
}
