use crate::interpreter::signal::{Result, Signal};
use crate::interpreter::{Exec, Interpreter};
use crate::object::{Closure, Method, Module, StructDef};
use crate::env::Bindings;
use crate::{Error, Imm, Mut, Object};
use axi_syntax::{Assign, Body, ElseBranch, Expr, FnDef, For, If, Import, Let, Raise,
                 Return, Stmt, Switch, Try, While};
use std::collections::HashMap;

impl Exec for Stmt {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        match self {
            Stmt::Expr(expr) => {
                interp.eval(expr)?;
                Ok(())
            }
            
            Stmt::FnDef(node) => interp.exec(node),
            Stmt::Module(node) => interp.exec(node),
            Stmt::StructDef(node) => interp.exec(node),
            Stmt::Import(node) => interp.exec(node),
            
            Stmt::Let(node) => interp.exec(node),
            Stmt::Assign(node) => interp.exec(node),
            
            Stmt::If(node) => interp.exec(node),
            Stmt::Switch(node) => interp.exec(node),
            
            Stmt::While(node) => interp.exec(node),
            Stmt::For(node) => interp.exec(node),
            
            Stmt::Break => Err(Signal::Break),
            Stmt::Continue => Err(Signal::Continue),
            
            Stmt::Return(node) => interp.exec(node),
            Stmt::Raise(node) => interp.exec(node),
            
            Stmt::Try(node) => interp.exec(node),
        }
    }
}

impl Exec for FnDef {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        let params = self.params
            .iter()
            .map(|i| i.0.clone())
            .collect();
        let body = Body::Block(self.body.clone());

        let closure = Closure::new(
            params,
            body,
            // share so we can define the closure into its own captured env
            interp.env.shared(),
        );

        interp.env.define(&self.ident.0, closure.into());
        // detach so the closure captures a snapshot, not a reference to the live env
        interp.env.detach();

        Ok(())
    }
}

impl Exec for axi_syntax::Module {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        let snapshot = interp.with_env(
            interp.env.child(),
            |interp| -> Result<Bindings> {
                interp.exec(&self.body)?;
                Ok(interp.env.snapshot())
            },
        )?;

        let module = Module::new(snapshot);
        interp.env.define(&self.ident.0, module.into());

        Ok(())
    }
}

impl Exec for axi_syntax::StructDef {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        let mut methods = HashMap::new();

        for def in &self.methods {
            // we intentionally duplicate `FnDef` -> `Closure` creation here and in `FnDef::exec`,
            // because sharing this logic would hide capture semantics
            let params = def.params
                .iter()
                .map(|i| i.0.clone())
                .collect();
            let body = Body::Block(def.body.clone());

            let closure = Imm::new(Closure::new(
                params,
                body,
                // share so we can define the closure into its own captured env
                interp.env.shared(),
            ));

            let first_param = closure.params()
                .first()
                .map(String::as_str);
            let method = match first_param {
                Some("self") => Method::Instance(closure),
                _ => Method::Static(closure),
            };

            methods.insert(def.ident.0.clone(), method);
        }

        let fields = self.fields
            .iter()
            .map(|i| i.0.clone())
            .collect();
        let def = StructDef::new(&self.ident, fields, methods);

        interp.env.define(&self.ident.0, def.into());
        // same trick as `FnDef::exec`, the struct isn't defined yet when we
        // build its methods, so we share the env, define the struct, then detach
        interp.env.detach();

        Ok(())
    }
}

impl Exec for Import {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        let (last, middle) = self.path
            .split_last()
            .ok_or(Error::raise("empty import path"))?;

        let first = &middle[0];
        let mut current = interp.env.lookup(first)?;

        for segment in self.path.iter().skip(1) {
            let module: Mut<Module> = current.try_into()?;
            current = module
                .borrow()
                .lookup(segment)
                .ok_or_else(|| Error::Undefined(segment.to_string()))?;
        }

        let ident = self.alias.as_ref().unwrap_or(last);
        interp.env.define(ident, current);

        Ok(())
    }
}

impl Exec for Let {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        let init = interp.eval(&self.init)?;
        interp.env.define(&self.ident.0, init);
        Ok(())
    }
}

impl Exec for Assign {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        let value = interp.eval(&self.value)?;

        match &self.target {
            Expr::Ident(ident) => {
                interp.env.assign(ident, value)?;
                Ok(())
            }
            Expr::Member(node) => {
                let assigned = match interp.eval(node.object.as_ref())? {
                    Object::Module(module) => module
                        .borrow_mut()
                        .assign(&node.property, value),
                    Object::Instance(instance) => instance
                        .borrow_mut()
                        .assign(&node.property, value),
                    _ => false,
                };

                if assigned {
                   Ok(())
                } else {
                    Err(Error::Undefined(node.property.0.clone()).into())
                }
            }
            Expr::Index(node) => {
                let object = interp.eval(node.object.as_ref())?;
                let key = interp.eval(node.key.as_ref())?;
                Ok(interp.index_set(object, key, value)?)
            }
            _ => Err(Error::raise("invalid assignment target").into())
        }
    }
}

impl Exec for If {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        interp.with_scope(|interp| {
            if interp.eval(&self.cond)?.is_truthy() {
                interp.exec(&self.then_branch)
            } else if let Some(else_branch) = &self.else_branch {
                interp.exec(else_branch)
            } else {
                Ok(())
            }
        })
    }
}

impl Exec for ElseBranch {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        match self {
            Self::If(node) => interp.exec(node.as_ref()),
            Self::Else(block) => interp.exec(block),
        }
    }
}

impl Exec for Switch {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        let on = interp.eval(&self.on)?;

        for case in &self.cases {
            if interp.eval(&case.value)? == on {
                interp.eval(&case.body)?;
                return Ok(());
            }
        }

        match &self.wildcard {
            None => Ok(()),
            Some(wildcard) => {
                interp.eval(wildcard)?;
                Ok(())
            },
        }
    }
}

impl Exec for While {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        while interp.eval(&self.cond)?.is_truthy() {
            let result = interp.with_scope(|interp| {
                interp.exec(&self.body)
            });

            match result {
                Ok(()) => {},
                Err(Signal::Break) => break,
                Err(Signal::Continue) => continue,
                Err(s) => return Err(s),
            }
        }

        Ok(())
    }
}

impl Exec for For {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        let iter = interp.eval(&self.iter)?;
        let items = interp.iter(iter)?;

        interp.with_scope(|interp| {
            for item in items {
                interp.env.define(&self.binding.0, item);

                match interp.exec(&self.body) {
                    Ok(()) => {},
                    Err(Signal::Break) => break,
                    Err(Signal::Continue) => continue,
                    Err(s) => return Err(s),
                }
            }

            Ok(())
        })
    }
}

impl Exec for Return {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        let value = interp.eval(&self.value)?;
        Err(Signal::Return(value))
    }
}

impl Exec for Raise {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        let error = interp.eval(&self.error)?;
        Err(Error::raise(error).into())
    }
}

impl Exec for Try {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        let mut result = interp.exec(&self.body);

        if let Err(Signal::Error(e)) = result {
            result = interp.with_scope(|interp| {
                interp.env.define(&self.catch.binding.0, e.to_string().into());
                interp.exec(&self.catch.body)
            });
        }

        if let Some(finally) = &self.finally {
            interp.exec(finally)?;
        }

        result
    }
}
