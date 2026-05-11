use crate::parser::common::parse_delimited;
use crate::parser::stream::{Parse, TokenStream};
use crate::{Error, Result};
use axi_syntax::{Body, Closure, Expr, Ident, List, Lit, Map, Token};

pub(super) fn parse(stream: &mut TokenStream) -> Result<Expr> {
    match stream.peek()? {
        Token::Nil
        | Token::Int(_)
        | Token::Float(_)
        | Token::Bool(_)
        | Token::Char(_)
        | Token::Str(_) => stream.parse::<Lit>().map(Expr::from),

        Token::Ident(_) => stream.parse::<Ident>().map(Expr::from),
        Token::LParen => parse_grouped(stream).map(Expr::from),
        Token::LBrack => parse_list(stream).map(Expr::from),
        Token::LBrace => parse_map(stream).map(Expr::from),
        Token::Pipe => parse_closure(stream).map(Expr::from),

        t => Err(Error::UnexpectedToken(t.to_string())),
    }
}

fn parse_grouped(stream: &mut TokenStream) -> Result<Expr> {
    stream.expect(&Token::LParen)?;
    let expr = stream.parse::<Expr>()?;
    stream.expect(&Token::RParen)?;
    Ok(expr)
}

fn parse_list(stream: &mut TokenStream) -> Result<List> {
    let elems = parse_delimited(stream, &Token::LBrack, &Token::RBrack, Expr::parse)?;
    Ok(List { elems })
}

fn parse_map(stream: &mut TokenStream) -> Result<Map> {
    let entries = parse_delimited(
        stream, &Token::LBrace, &Token::RBrace,
        |stream| {
            Ok((
                stream.parse::<Expr>()?,
                stream.parse::<Expr>()?,
            ))
        },
    )?;

    Ok(Map { entries })
}

fn parse_closure(stream: &mut TokenStream) -> Result<Closure> {
    let params = parse_delimited(stream, &Token::Pipe, &Token::Pipe, Ident::parse)?;
    stream.expect(&Token::Arrow)?;
    let body = stream.parse::<Body>()?;
    Ok(Closure { params, body: body.into() })
}

impl Parse for Lit {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        Ok(match stream.advance()? {
            Token::Nil => Self::Nil,
            Token::Int(n) => Self::Int(*n),
            Token::Float(n) => Self::Float(*n),
            Token::Bool(b) => Self::Bool(*b),
            Token::Char(c) => Self::Char(*c),
            Token::Str(s) => Self::Str(s.clone()),
            t => return Err(Error::UnexpectedToken(t.to_string())),
        })
    }
}
