use std::collections::HashMap;
use crate::env::Bindings;
use crate::{NativeFn, NativeMethod, Object};
use crate::object::{Method, Module, StructDef};

pub type Loader = fn(&mut Setup);

pub struct Setup<'a>(&'a mut Bindings);

impl<'a> Setup<'a> {
    pub(crate) fn new(bindings: &'a mut Bindings) -> Self {
        Self(bindings)
    }

    pub fn define(&mut self, ident: impl Into<String>, object: impl Into<Object>) -> &mut Self {
        self.0.insert(ident.into(), object.into());
        self
    }

    pub fn native_fn(&mut self, native: NativeFn) -> &mut Self {
        self.define(native.ident, native)
    }

    pub fn module(&mut self, ident: impl Into<String>, f: impl FnOnce(&mut Setup)) -> &mut Self {
        let mut bindings = Bindings::new();
        f(&mut Setup::new(&mut bindings));
        self.define(ident, Module::new(bindings))
    }

    pub fn struct_def(
        &mut self,
        ident: impl Into<String>,
        f: impl FnOnce(&mut StructBuilder),
    ) -> &mut Self {
        let mut builder = StructBuilder::new();
        f(&mut builder);

        let ident = ident.into();
        self.define(ident.clone(), builder.build(ident))
    }
}

pub struct StructBuilder {
    fields: Vec<String>,
    methods: HashMap<String, Method>,
}

impl StructBuilder {
    fn new() -> Self {
        Self {
            fields: Vec::new(),
            methods: HashMap::new(),
        }
    }

    fn build(self, ident: impl Into<String>) -> StructDef {
        StructDef::new(ident, self.fields, self.methods)
    }

    pub fn field(&mut self, ident: impl Into<String>) -> &mut Self {
        self.fields.push(ident.into());
        self
    }

    pub fn method(&mut self, native: NativeMethod) -> &mut Self {
        self.methods.insert(native.ident.into(), Method::Native(native));
        self
    }
}

