use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use crate::{Error, Result, Object};

pub(crate) type Bindings = HashMap<String, Object>;

#[derive(Debug)]
pub(crate) struct Env {
    globals: Rc<Bindings>,
    locals: Rc<RefCell<Vec<Bindings>>>,
}

impl Env {
    fn from_parts(globals: Rc<Bindings>, locals: Vec<Bindings>) -> Self {
        let locals = Rc::new(RefCell::new(locals));
        Self { globals, locals }
    }

    fn with_locals(&self, locals: Vec<Bindings>) -> Self {
        Self::from_parts(Rc::clone(&self.globals), locals)
    }

    fn push_scope(&mut self) {
        self.locals.borrow_mut().push(Bindings::new())
    }

    fn pop_scope(&mut self) {
        let mut locals = self.locals.borrow_mut();
        assert!(locals.len() > 1, "outermost local scope cannot be exited");
        locals.pop();
    }
}

impl Env {
    pub(crate) fn new(globals: Bindings) -> Self {
        Self::from_parts(Rc::new(globals), vec![Bindings::new()])
    }

    pub(crate) fn enter_scope(&mut self) -> ScopeGuard {
        ScopeGuard::new(self.shared())
    }

    pub(crate) fn define(&mut self, ident: impl Into<String>, object: Object) {
        self.locals
            .borrow_mut()
            .last_mut()
            .unwrap()
            .insert(ident.into(), object);
    }

    pub(crate) fn assign(&mut self, ident: impl Into<String>, object: Object) -> Result<()> {
        let ident = ident.into();

        for scope in self.locals
            .borrow_mut()
            .iter_mut()
            .rev()
        {
            if let Some(old) = scope.get_mut(&ident) {
                *old = object;
                return Ok(());
            }
        }

        Err(Error::Undefined(ident))
    }

    pub(crate) fn lookup(&self, ident: &str) -> Result<Object> {
        self.locals
            .borrow()
            .iter()
            .find_map(|scope| scope.get(ident))
            .or_else(|| self.globals.get(ident))
            .cloned()
            .ok_or_else(|| Error::Undefined(ident.to_string()))
    }
}

impl Env {
    pub(crate) fn shared(&self) -> Self {
        // shallow clone: shares globals/locals via `Rc`
        // this could be done by deriving `Clone`, but that loses semantics
        Self {
            globals: Rc::clone(&self.globals),
            locals: Rc::clone(&self.locals),
        }
    }

    pub(crate) fn child(&self) -> Self {
        // share globals with fresh local scope stack
        self.with_locals(vec![Bindings::new()])
    }

    pub(crate) fn fork(&self) -> Self {
        // share globals but clone the current local scope stack
        self.with_locals(self.locals.borrow().clone())
    }

    pub(crate) fn detach(&mut self) {
        // replace shared locals with an owned snapshot
        let snapshot = self.locals.borrow().clone();
        self.locals = Rc::new(RefCell::new(snapshot));
    }

    pub(crate) fn snapshot(&self) -> Bindings {
        // flatten scope stack so inner bindings override outer ones
        let mut snapshot = Bindings::new();

        for scope in self.locals.borrow().iter() {
            snapshot.extend(scope.clone());
        }

        snapshot
    }
}

pub(crate) struct ScopeGuard(Env);

impl ScopeGuard {
    fn new(mut env: Env) -> Self {
        env.push_scope();
        Self(env)
    }
}

impl Drop for ScopeGuard {
    fn drop(&mut self) {
        self.0.pop_scope();
    }
}