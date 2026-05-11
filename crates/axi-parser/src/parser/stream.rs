use axi_syntax::Token;
use crate::{Error, Result};

pub(super) trait Parse: Sized {
    fn parse(stream: &mut TokenStream) -> Result<Self>;
}

pub(super) struct TokenStream<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> TokenStream<'a> {
    pub(super) fn new(tokens: &'a [Token]) -> Self {
        Self { tokens, pos: 0 }
    }

    pub(super) fn parse<T: Parse>(&mut self) -> Result<T> {
        T::parse(self)
    }

    pub(super) fn is_at_end(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    pub(super) fn peek(&self) -> Result<&Token> {
        self.tokens
            .get(self.pos)
            .ok_or(Error::UnexpectedEof)
    }

    pub(super) fn advance(&mut self) -> Result<&Token> {
        let token = self.tokens
            .get(self.pos)
            .ok_or(Error::UnexpectedEof)?;
        self.pos += 1;
        Ok(token)
    }

    pub(super) fn expect(&mut self, token: &Token) -> Result<()> {
        match self.peek()? {
            t if t == token => {
                self.advance()?;
                Ok(())
            }
            t => Err(Error::UnexpectedToken(t.to_string())),
        }
    }

    pub(super) fn check(&self, token: &Token) -> bool {
        self.peek().map_or(false, |t| t == token)
    }

    pub(super) fn advance_if(&mut self, token: &Token) -> bool {
        if self.check(token) {
            self.advance().is_ok()
        } else {
            false
        }
    }
}
