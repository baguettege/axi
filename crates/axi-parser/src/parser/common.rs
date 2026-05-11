use axi_syntax::{Block, Body, Expr, Ident, Stmt, Token};
use crate::{Error, Result};
use crate::parser::stream::{Parse, TokenStream};

impl Parse for Block {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        stream.expect(&Token::LBrace)?;

        let mut stmts = Vec::new();
        while !stream.check(&Token::RBrace) {
            stmts.push(stream.parse::<Stmt>()?);
        }

        stream.expect(&Token::RBrace)?;
        Ok(Self(stmts))
    }
}

impl Parse for Body {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        Ok(if stream.check(&Token::LBrace) {
            Self::Block(stream.parse::<Block>()?)
        } else {
            Self::Expr(stream.parse::<Expr>()?)
        })
    }
}

impl Parse for Ident {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        match stream.advance()? {
            Token::Ident(i) => Ok(Self(i.clone())),
            t => Err(Error::UnexpectedToken(t.to_string())),
        }
    }
}

pub(super) fn parse_delimited<T>(
    stream: &mut TokenStream,
    start: &Token,
    end: &Token,
    mut f: impl FnMut(&mut TokenStream) -> Result<T>,
) -> Result<Vec<T>> {
    stream.expect(start)?;
    let mut items = Vec::new();

    if stream.advance_if(end) { return Ok(items); }

    loop {
        items.push(f(stream)?);
        if !stream.advance_if(&Token::Comma) { break; }
    }

    stream.expect(end)?;
    Ok(items)
}
