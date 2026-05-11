mod args;
mod ctx;
mod object;

pub use args::Args;
pub use ctx::Ctx;
pub use object::NativeObject;

pub(crate) use ctx::Runtime;

use crate::{Object, Result};

#[derive(Debug, Copy, Clone)]
pub struct NativeFn {
    pub(crate) ident: &'static str,
    pub(crate) func: fn(&mut Ctx, Args) -> Result<Object>,
}

#[derive(Debug, Copy, Clone)]
pub struct NativeMethod {
    pub(crate) ident: &'static str,
    pub(crate) func: fn(&mut Ctx, Object, Args) -> Result<Object>,
}

impl NativeFn {
    pub const fn new(
        ident: &'static str,
        func: fn(&mut Ctx, Args) -> Result<Object>,
    ) -> Self {
        Self { ident, func }
    }
}

impl NativeMethod {
    pub const fn new(
        ident: &'static str,
        func: fn(&mut Ctx, Object, Args) -> Result<Object>,
    ) -> Self {
        Self { ident, func }
    }
}

mod macros {
    #[macro_export]
    macro_rules! nfn {
        ($ident:literal, $func:expr) => {
            $crate::NativeFn::new($ident, $func);
        };
    }

    #[macro_export]
    macro_rules! nmethod {
        ($ident:literal, $func:expr) => {
            $crate::NativeMethod::new($ident, $func);
        };
    }
}
