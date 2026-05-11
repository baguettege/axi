mod postfix;
mod primary;
mod bp;
mod infix;
mod prefix;

use crate::parser::stream::{Parse, TokenStream};
use crate::Result;
use axi_syntax::Expr;

impl Parse for Expr {
    fn parse(stream: &mut TokenStream) -> Result<Self> {
        let lhs = prefix::parse(stream)?;
        infix::parse(stream, lhs, bp::MIN)
    }
}
