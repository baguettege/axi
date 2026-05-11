pub mod prelude;

mod method;

pub use method::MethodProvider;

use axi_api::runtime::{Loader, Setup};

pub const LOADER: Loader = loader;

pub fn loader(setup: &mut Setup) {
    setup.module("std", |setup| {
        prelude::loader(setup);
    });
}
