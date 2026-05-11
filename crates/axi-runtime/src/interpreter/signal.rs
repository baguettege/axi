use crate::{Error, Object};

pub(super) type Result<T> = std::result::Result<T, Signal>;

#[derive(Debug)]
pub(super) enum Signal {
    Error(Error),
    Return(Object),
    Break,
    Continue,
}

impl From<Error> for Signal {
    fn from(error: Error) -> Self {
        Self::Error(error)
    }
}

impl From<Signal> for Error {
    fn from(signal: Signal) -> Self {
        match signal {
            Signal::Error(e) => e,
            Signal::Return(_) => Error::raise("return outside of function"),
            Signal::Break => Error::raise("break outside of loop"),
            Signal::Continue => Error::raise("continue outside of loop"),
        }
    }
}
