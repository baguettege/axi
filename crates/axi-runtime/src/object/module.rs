use crate::env::Bindings;
use crate::Object;

#[derive(Debug)]
pub(crate) struct Module(Bindings);

impl Module {
    pub(crate) fn new(bindings: Bindings) -> Self {
        Self(bindings)
    }

    pub(crate) fn assign(&mut self, ident: impl Into<String>, object: Object) -> bool {
        // return `true` if `ident` was found in this module
        let ident = ident.into();

        if let Some(old) = self.0.get_mut(&ident) {
            *old = object;
            true
        } else {
            false
        }
    }

    pub(crate) fn lookup(&self, ident: &str) -> Option<Object> {
        self.0.get(ident).cloned()
    }
}
