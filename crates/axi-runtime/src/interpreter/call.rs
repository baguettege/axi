use crate::env::Bindings;
use crate::interpreter::signal::Signal;
use crate::interpreter::{methods, Interpreter};
use crate::object::{BoundMethod, Closure, Instance, Method, StructDef};
use crate::Result;
use crate::{Error, Imm, Object};
use axi_syntax::Body;

impl Interpreter<'_> {
    pub(super) fn call(&mut self, callee: Object, args: &[Object]) -> Result<Object> {
        match callee {
            Object::Closure(closure) => closure.call(self, args),
            Object::NativeFn(n) => native::call_fn(self, n, args),
            Object::BoundMethod(bound) => bound.call(self, args),
            Object::StructDef(def) => def.call(self, args),
            _ => Err(Error::raise(format!("{} is not callable", callee.ty())).into()),
        }
    }

    pub(super) fn call_method(
        &mut self,
        object: Object,
        ident: &str,
        args: &[Object],
    ) -> Result<Object> {
        if let Some(native) = self.method_for(&object, ident) {
            return native::call_method(self, native, object, args);
        }

        match &object {
            Object::Native(native) => {
                let method = methods::lookup(native.borrow().methods(), ident)
                    .ok_or_else(|| Error::Undefined(ident.to_string()))?;
                native::call_method(self, method, object.clone(), args)
            }
            Object::Instance(instance) => {
                let method = instance
                    .borrow()
                    .def()
                    .method(ident)
                    .ok_or_else(|| Error::Undefined(ident.to_string()))?;
                self.call(BoundMethod::new(object, method).into(), args)
            }
            _ => Err(Error::raise(
                format!("could not find method `{ident}` on {}", object.ty()),
            ).into()),
        }
    }
}

trait Call {
    fn call(self, interp: &mut Interpreter, args: &[Object]) -> Result<Object>;
}

impl Call for Imm<Closure> {
    fn call(self, interp: &mut Interpreter, args: &[Object]) -> Result<Object> {
        let args = normalize_args(args, self.params().len());

        interp.with_env(self.env().shared(), |interp: &mut Interpreter| {
            interp.with_scope(|interp| {
                for (param, arg) in self.params().iter().zip(args) {
                    interp.env.define(param, arg);
                }

                let result = match self.body() {
                    Body::Expr(expr) => interp.eval(expr),
                    Body::Block(block) => interp.exec(block).map(|()| Object::Nil),
                };

                match result {
                    Ok(val) => Ok(val),
                    Err(Signal::Return(val)) => Ok(val),
                    Err(Signal::Error(e)) => Err(e),
                    Err(Signal::Break) => Err(Error::raise("break outside of loop").into()),
                    Err(Signal::Continue) => Err(Error::raise("continue outside of loop").into()),
                }
            })
        })
    }
}

impl Call for Imm<BoundMethod> {
    fn call(self, interp: &mut Interpreter, args: &[Object]) -> Result<Object> {
        match self.method() {
            Method::Instance(closure) => {
                let mut args = args.to_vec();
                args.insert(0, self.receiver());
                closure.call(interp, &args)
            }
            Method::Static(closure) => closure.call(interp, args),
            Method::Native(n) => native::call_method(interp, n, self.receiver(), args),
        }
    }
}

impl Call for Imm<StructDef> {
    fn call(self, _interp: &mut Interpreter, args: &[Object]) -> Result<Object> {
        let args = normalize_args(args, self.fields().len());
        let mut fields = Bindings::new();

        for (field, arg) in self.fields().iter().zip(args) {
            fields.insert(field.clone(), arg);
        }

        Ok(Instance::new(self, fields).into())
    }
}

fn normalize_args(args: &[Object], len: usize) -> Vec<Object> {
    if args.len() < len {
        let mut args = args.to_vec();
        args.resize(len, Object::Nil);
        args
    } else {
        args[..len].to_vec()
    }
}

mod native {
    use crate::interpreter::Interpreter;
    use crate::{Args, Ctx, NativeFn, NativeMethod, Object, Result};

    pub(super) fn call_fn(
        interp: &mut Interpreter,
        native: NativeFn,
        args: &[Object],
    ) -> Result<Object> {
        (native.func)(&mut Ctx::new(interp), Args::new(args))
    }

    pub(super) fn call_method(
        interp: &mut Interpreter,
        native: NativeMethod,
        callee: Object,
        args: &[Object],
    ) -> Result<Object> {
        (native.func)(&mut Ctx::new(interp), callee, Args::new(args))
    }
}
