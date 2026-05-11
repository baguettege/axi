use axi_api::runtime;
use axi_api::runtime::{NativeMethod, Object};

pub struct MethodProvider;

impl runtime::MethodProvider for MethodProvider {
    fn methods_for(&self, _object: &Object) -> Option<&'static [NativeMethod]> {
        None
    }
}
