use crate::interpreter::Interpreter;
use crate::native::Runtime;
use crate::object::Instance;
use crate::{Error, Mut, Object, Result};
use axi_syntax::Program;

impl Runtime for Interpreter<'_> {
    fn eval(&mut self, program: &Program) -> Result<()> {
        self.exec(program).map_err(Error::from)
    }

    fn lookup(&self, ident: &str) -> Result<Object> {
        self.env.lookup(ident)
    }

    fn call(&mut self, callee: Object, args: &[Object]) -> Result<Object> {
        Ok(self.call(callee, args)?)
    }

    fn call_method(&mut self, object: Object, method: &str, args: &[Object]) -> Result<Object> {
        Ok(self.call_method(object, method, args)?)
    }

    fn field(&self, instance: Object, ident: &str) -> Result<Object> {
        let instance: Mut<Instance> = instance.try_into()?;
        if let Some(field) = instance.borrow().field(ident) {
            Ok(field)
        } else {
            Err(Error::Undefined(ident.to_string()))
        }
    }

    fn assign(&mut self, instance: Object, ident: &str, value: Object) -> Result<()> {
        let instance: Mut<Instance> = instance.try_into()?;
        if instance.borrow_mut().assign(ident, value) {
            Ok(())
        } else {
            Err(Error::Undefined(ident.to_string()))
        }
    }

    fn show(&mut self, object: Object) -> Result<String> {
        self.show(object)
    }

    fn index(&mut self, object: Object, key: Object) -> Result<Object> {
        self.index(object, key)
    }

    fn index_set(&mut self, object: Object, key: Object, value: Object) -> Result<()> {
        self.index_set(object, key, value)
    }

    fn iter(&mut self, object: Object) -> Result<Vec<Object>> {
        self.iter(object)
    }
}
