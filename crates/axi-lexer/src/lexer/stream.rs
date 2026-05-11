use crate::{Error, Result};

pub(super) struct CharStream<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> CharStream<'a> {
    pub(super) fn new(input: &'a str) -> Self {
        Self { input, pos: 0 }
    }

    pub(super) fn is_at_end(&self) -> bool {
        self.pos >= self.input.len()
    }

    pub(super) fn ahead(&self, n: usize) -> Option<char> {
        self.input[self.pos + n..].chars().next()
    }

    pub(super) fn peek(&self) -> Option<char> {
        self.ahead(0)
    }

    pub(super) fn advance(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    pub(super) fn expect(&mut self, c: char) -> Result<()> {
        match self.advance().ok_or(Error::UnexpectedEof)? {
            ch if ch == c => Ok(()),
            ch => Err(Error::UnexpectedChar(ch))
        }
    }

    pub(super) fn scan<F: FnOnce(&mut Self)>(&mut self, f: F) -> &str {
        let start = self.pos;
        f(self);
        &self.input[start..self.pos]
    }

    pub(super) fn advance_if(&mut self, c: char) -> bool {
        match self.peek() {
            Some(ch) if ch == c => {
                self.advance();
                true
            }
            _ => false,
        }
    }

    pub(super) fn advance_by(&mut self, n: usize) -> &str {
        self.scan(|this| {
            for _ in 0..n {
                if this.advance().is_none() { break; }
            }
        })
    }

    pub(super) fn advance_while<F: Fn(char) -> bool>(&mut self, f: F) -> &str {
        self.scan(|this| {
            while matches!(this.peek(), Some(c) if f(c)) {
                this.advance();
            }
        })
    }
}
