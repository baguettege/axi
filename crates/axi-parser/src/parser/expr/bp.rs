use axi_syntax::BinOp;

pub(super) const MIN: u8 = 0;

pub(super) fn of(op: BinOp) -> u8 {
    match op {
        BinOp::Mul | BinOp::Div | BinOp::Mod  => 6,
        BinOp::Add | BinOp::Sub => 5,
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => 4,
        BinOp::Is | BinOp::Eq | BinOp::Ne => 3,
        BinOp::And => 2,
        BinOp::Or => 1,
    }
}
