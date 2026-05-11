use std::fmt::Display;
use crate::Object;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("raised: {0}")]
    Raised(Object),
    #[error("type error: {0}")]
    TypeError(String),
    #[error("cannot find `{0}` in this scope")]
    Undefined(String),
}

impl Error {
    pub(crate) fn invalid_binop(
        lhs: impl Display,
        op: impl Display,
        rhs: impl Display,
    ) -> Self {
        Self::TypeError(format!("cannot apply `{op}` to `{lhs}` and `{rhs}`"))
    }

    pub(crate) fn invalid_unop(op: impl Display, ty: impl Display) -> Self {
        Self::TypeError(format!("cannot apply `{op}` to `{ty}`"))
    }
}

impl Error {
    pub fn raise(object: impl Into<Object>) -> Self {
        Self::Raised(object.into())
    }

    pub fn type_mismatch(expected: impl Display, got: impl Display) -> Self {
        Self::TypeError(format!("expected {expected}, got {got}"))
    }

    pub fn index_out_of_bounds(index: usize, len: usize) -> Self {
        Self::raise(format!("index {index} out of bounds for length {len}"))
    }
}
