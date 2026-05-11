use axi_syntax::Token;
use crate::{Error, Result};
use crate::parser::stream::{Parse, TokenStream};

macro_rules! impl_parse {
    ($ty:ty, $pat:pat => $expr:expr) => {
        impl Parse for $ty {
            fn parse(stream: &mut TokenStream) -> Result<Self> {
                match stream.advance()? {
                    $pat => Ok($expr),
                    t => Err(Error::UnexpectedToken(t.to_string())),
                }
            }
        }
    };
}

impl_parse!(i64, Token::Int(n) => *n);
impl_parse!(f64, Token::Float(n) => *n);
impl_parse!(bool, Token::Bool(b) => *b);
impl_parse!(char, Token::Char(c) => *c);
impl_parse!(String, Token::Str(s) => s.clone());
