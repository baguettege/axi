use axi_syntax::{Assign, Block, Body, Case, Catch, ElseBranch, Expr, FnDef, For, Ident, If,
                 Import, Let, Module, Raise, Return, Stmt, StructDef, Switch, Token, Try, While};
use crate::parser::common::parse_delimited;
use crate::parser::stream::{Parse, TokenStream};
use crate::Result;

impl Parse for Stmt {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        match stream.peek()? {
            Token::Fn => stream.parse::<FnDef>().map(Self::from),
            Token::Module => stream.parse::<Module>().map(Self::from),
            Token::Struct => stream.parse::<StructDef>().map(Self::from),
            Token::Import => stream.parse::<Import>().map(Self::from),

            Token::Let => stream.parse::<Let>().map(Self::from),

            Token::If => stream.parse::<If>().map(Self::from),
            Token::Switch => stream.parse::<Switch>().map(Self::from),

            Token::While => stream.parse::<While>().map(Self::from),
            Token::For => stream.parse::<For>().map(Self::from),

            Token::Break => { stream.advance()?; Ok(Self::Break) }
            Token::Continue => { stream.advance()?; Ok(Self::Continue) }

            Token::Return => stream.parse::<Return>().map(Self::from),
            Token::Raise => stream.parse::<Raise>().map(Self::from),

            Token::Try => stream.parse::<Try>().map(Self::from),

            _ => {
                let expr = stream.parse::<Expr>()?;

                let stmt = if stream.advance_if(&Token::Assign) {
                    let value = stream.parse::<Expr>()?;
                    Assign { target: expr, value }.into()
                } else {
                    expr.into()
                };

                stream.expect(&Token::Semicolon)?;
                Ok(stmt)
            }
        }
    }
}

impl Parse for FnDef {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        stream.expect(&Token::Fn)?;

        let ident = stream.parse::<Ident>()?;
        let params = parse_delimited(stream, &Token::LParen, &Token::RParen, Ident::parse)?;
        let body = stream.parse::<Block>()?;

        Ok(Self { ident, params, body })
    }
}

impl Parse for Module {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        stream.expect(&Token::Module)?;

        let ident = stream.parse::<Ident>()?;
        let body = stream.parse::<Block>()?;

        Ok(Self { ident, body })
    }
}

impl Parse for StructDef {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        stream.expect(&Token::Struct)?;
        let ident = stream.parse::<Ident>()?;
        let fields = parse_delimited(stream, &Token::LParen, &Token::RParen, Ident::parse)?;

        stream.expect(&Token::LBrace)?;
        let mut methods = Vec::new();

        while !stream.check(&Token::RBrace) {
            methods.push(stream.parse::<FnDef>()?)
        }

        stream.expect(&Token::RBrace)?;
        Ok(Self { ident, fields, methods })
    }
}

impl Parse for Import {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        stream.expect(&Token::Import)?;
        let mut path = vec![stream.parse::<Ident>()?];

        while stream.advance_if(&Token::Dot) {
            path.push(stream.parse::<Ident>()?);
        }

        let alias = stream
            .advance_if(&Token::As)
            .then(|| stream.parse::<Ident>())
            .transpose()?;

        stream.expect(&Token::Semicolon)?;
        Ok(Self { path, alias })
    }
}

impl Parse for Let {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        stream.expect(&Token::Let)?;
        let ident = stream.parse::<Ident>()?;

        stream.expect(&Token::Assign)?;
        let init = stream.parse::<Expr>()?;

        stream.expect(&Token::Semicolon)?;
        Ok(Self { ident, init })
    }
}

impl Parse for If {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        stream.expect(&Token::If)?;
        let cond = stream.parse::<Expr>()?;

        let then_branch = stream.parse::<Block>()?;
        let else_branch = stream
            .advance_if(&Token::Else)
            .then(|| stream.parse::<ElseBranch>())
            .transpose()?;

        Ok(Self { cond, then_branch, else_branch })
    }
}

impl Parse for ElseBranch {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        Ok(if stream.advance_if(&Token::If) {
            Self::If(stream.parse::<If>()?.into())
        } else {
            Self::Else(stream.parse::<Block>()?)
        })
    }
}

impl Parse for Switch {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        stream.expect(&Token::Switch)?;
        let on = stream.parse::<Expr>()?;

        stream.expect(&Token::LBrace)?;

        let mut cases = Vec::new();
        while !matches!(stream.peek(), Ok(Token::RBrace | Token::Underscore)) {
            cases.push(stream.parse::<Case>()?);
            stream.expect(&Token::Comma)?;
        }

        let wildcard = stream
            .advance_if(&Token::Underscore)
            .then(|| {
                stream.expect(&Token::Arrow)?;
                stream.parse::<Body>()
            })
            .transpose()?;

        stream.expect(&Token::RBrace)?;
        Ok(Self { on, cases, wildcard })
    }
}

impl Parse for Case {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        let value = stream.parse::<Expr>()?;
        stream.expect(&Token::Arrow)?;

        let body = stream.parse::<Body>()?;
        Ok(Self { value, body })
    }
}

impl Parse for While {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        stream.expect(&Token::While)?;

        let cond = stream.parse::<Expr>()?;
        let body = stream.parse::<Block>()?;

        Ok(Self { cond, body })
    }
}

impl Parse for For {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        stream.expect(&Token::For)?;
        let binding = stream.parse::<Ident>()?;

        stream.expect(&Token::In)?;
        let iter = stream.parse::<Expr>()?;

        let body = stream.parse::<Block>()?;
        Ok(Self { binding, iter, body })
    }
}

impl Parse for Return {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        stream.expect(&Token::Return)?;

        let value = stream.parse::<Expr>()?;
        stream.expect(&Token::Semicolon)?;

        Ok(Self { value })
    }
}

impl Parse for Raise {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        stream.expect(&Token::Raise)?;

        let error = stream.parse::<Expr>()?;
        stream.expect(&Token::Semicolon)?;

        Ok(Self { error })
    }
}

impl Parse for Try {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        stream.expect(&Token::Try)?;
        let body = stream.parse::<Block>()?;

        stream.expect(&Token::Catch)?;
        let catch = stream.parse::<Catch>()?;

        let finally = stream
            .advance_if(&Token::Finally)
            .then(|| stream.parse::<Block>())
            .transpose()?;

        Ok(Self { body, catch, finally })
    }
}

impl Parse for Catch {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        let binding = stream.parse::<Ident>()?;
        let body = stream.parse::<Block>()?;
        Ok(Self { binding, body })
    }
}
