use crate::env::Bindings;
use crate::object::method::Method;
use crate::{Imm, Object};
use std::collections::HashMap;

#[derive(Debug)]
pub(crate) struct StructDef {
    ident: String,
    fields: Vec<String>,
    methods: HashMap<String, Method>,
}

impl StructDef {
    pub(crate) fn new(
        ident: impl Into<String>,
        fields: Vec<String>,
        methods: HashMap<String, Method>,
    ) -> Self {
        let ident = ident.into();
        Self { ident, fields, methods }
    }
    
    pub(crate) fn ident(&self) -> &str {
        &self.ident
    }

    pub(crate) fn fields(&self) -> &[String] {
        &self.fields
    }

    pub(crate) fn method(&self, ident: &str) -> Option<Method> {
        self.methods.get(ident).cloned()
    }
}

#[derive(Debug)]
pub(crate) struct Instance {
    def: Imm<StructDef>,
    fields: Bindings,
}

impl Instance {
    pub(crate) fn new(def: Imm<StructDef>, fields: Bindings) -> Self {
        Self { def, fields }
    }

    pub(crate) fn def(&self) -> &StructDef {
        &self.def
    }

    pub(crate) fn fields(&self) -> &Bindings {
        &self.fields
    }

    pub(crate) fn field(&self, ident: &str) -> Option<Object> {
        self.fields.get(ident).cloned()
    }

    pub(crate) fn assign(&mut self, ident: &str, value: Object) -> bool {
        if let Some(old) = self.fields.get_mut(ident) {
            *old = value;
            true
        } else {
            false
        }
    }
}
