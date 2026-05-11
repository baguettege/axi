use axi_syntax::Program;
use crate::{Object, Result};

pub(crate) trait Runtime {
    fn eval(&mut self, program: &Program) -> Result<()>;

    fn lookup(&self, ident: &str) -> Result<Object>;

    fn call(&mut self, callee: Object, args: &[Object]) -> Result<Object>;
    fn call_method(&mut self, object: Object, method: &str, args: &[Object]) -> Result<Object>;

    fn field(&self, instance: Object, ident: &str) -> Result<Object>;
    fn assign(&mut self, instance: Object, ident: &str, value: Object) -> Result<()>;

    fn show(&mut self, object: Object) -> Result<String>;
    fn index(&mut self, object: Object, key: Object) -> Result<Object>;
    fn index_set(&mut self, object: Object, key: Object, value: Object) -> Result<()>;
    fn iter(&mut self, object: Object) -> Result<Vec<Object>>;
}

pub struct Ctx<'a>(&'a mut dyn Runtime);

impl<'a> Ctx<'a> {
    pub(crate) fn new(runtime: &'a mut impl Runtime) -> Self {
        Self(runtime)
    }

    pub fn eval(&mut self, program: &Program) -> Result<()> {
        self.0.eval(program)
    }

    pub fn call(&mut self, callee: Object, args: &[Object]) -> Result<Object> {
        self.0.call(callee, args)
    }

    pub fn call_method(&mut self, object: Object, method: &str, args: &[Object]) -> Result<Object> {
        self.0.call_method(object, method, args)
    }

    pub fn lookup(&self, ident: &str) -> Result<Object> {
        self.0.lookup(ident)
    }

    pub fn field(&self, instance: Object, ident: &str) -> Result<Object> {
        self.0.field(instance, ident)
    }

    pub fn assign(&mut self, instance: Object, ident: &str, value: Object) -> Result<()> {
        self.0.assign(instance, ident, value)
    }

    pub fn show(&mut self, object: Object) -> Result<String> {
        self.0.show(object)
    }

    pub fn index(&mut self, object: Object, key: Object) -> Result<Object> {
        self.0.index(object, key)
    }

    pub fn index_set(&mut self, object: Object, key: Object, value: Object) -> Result<()> {
        self.0.index_set(object, key, value)
    }

    pub fn iter(&mut self, object: Object) -> Result<Vec<Object>> {
        self.0.iter(object)
    }
}

