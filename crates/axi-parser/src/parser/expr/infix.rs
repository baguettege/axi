use axi_syntax::{BinOp, Binary, Expr, Ternary, Token};
use crate::parser::expr::{bp, prefix};
use crate::parser::stream::TokenStream;

pub(super) fn parse(stream: &mut TokenStream, mut lhs: Expr, min_bp: u8) -> crate::Result<Expr> {
    loop {
        if let Some(op) = peek_binop(stream) {
            if bp::of(op) < min_bp { break; }
            stream.advance()?;

            let rhs = prefix::parse(stream)?;
            let rhs = parse(stream, rhs, bp::of(op) + 1)?;

            lhs = Binary {
                lhs: lhs.into(),
                op,
                rhs: rhs.into(),
            }.into();
        } else if stream.check(&Token::If) {
            lhs = parse_ternary(stream, lhs)?.into();
        } else {
            break;
        }
    }

    Ok(lhs)
}

fn parse_ternary(stream: &mut TokenStream, cond: Expr) -> crate::Result<Ternary> {
    stream.expect(&Token::If)?;
    let then_branch = stream.parse::<Expr>()?;

    stream.expect(&Token::Else)?;
    let else_branch = stream.parse::<Expr>()?;

    Ok(Ternary {
        cond: cond.into(),
        then_branch: then_branch.into(),
        else_branch: else_branch.into(),
    })
}

fn peek_binop(stream: &TokenStream) -> Option<BinOp> {
    Some(match stream.peek().ok()? {
        Token::Star => BinOp::Mul,
        Token::Slash => BinOp::Div,
        Token::Percent => BinOp::Mod,

        Token::Plus => BinOp::Add,
        Token::Minus => BinOp::Sub,

        Token::Lt => BinOp::Lt,
        Token::Le => BinOp::Le,
        Token::Gt => BinOp::Gt,
        Token::Ge => BinOp::Ge,

        Token::Is => BinOp::Is,
        Token::EqEq => BinOp::Eq,
        Token::Ne => BinOp::Ne,

        Token::And => BinOp::And,

        Token::Or => BinOp::Or,

        _ => return None,
    })
}
