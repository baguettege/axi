use crate::interpreter::Interpreter;
use crate::{NativeMethod, Object};

pub trait MethodProvider {
    fn methods_for(&self, object: &Object) -> Option<&'static [NativeMethod]>;
}

impl Interpreter<'_> {
    pub(super) fn method_for(&self, object: &Object, ident: &str) -> Option<NativeMethod> {
        lookup(self.methods.methods_for(&object)?, ident)
    }
}

pub(super) fn lookup(methods: &[NativeMethod], ident: &str) -> Option<NativeMethod> {
    methods
        .iter()
        .find(|def| def.ident == ident)
        .copied()
}
