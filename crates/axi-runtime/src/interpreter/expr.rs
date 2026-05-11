use std::collections::HashMap;
use axi_syntax::{BinOp, Binary, Call, Expr, Ident, Index, List, Lit, Map, Member, Propagate, Ternary, UnOp, Unary};
use crate::interpreter::{Eval, Interpreter};
use crate::interpreter::signal::{Result, Signal};
use crate::{Error, Imm, MapKey, Object};
use crate::object::{BoundMethod, Closure, Method};

impl Eval for Expr {
    fn eval(&self, interp: &mut Interpreter) -> Result<Object> {
        match self {
            Expr::Lit(lit) => interp.eval(lit),
            Expr::Ident(ident) => interp.eval(ident),

            Expr::Binary(node) => interp.eval(node),
            Expr::Unary(node) => interp.eval(node),
            Expr::Ternary(node) => interp.eval(node),

            Expr::Call(node) => interp.eval(node),
            Expr::Member(node) => interp.eval(node),
            Expr::Index(node) => interp.eval(node),
            Expr::Propagate(node) => interp.eval(node),

            Expr::List(node) => interp.eval(node),
            Expr::Map(node) => interp.eval(node),

            Expr::Closure(node) => interp.eval(node),
        }
    }
}

impl Eval for Lit {
    fn eval(&self, _interp: &mut Interpreter) -> Result<Object> {
        Ok(match self {
            Self::Nil => Object::Nil,
            Self::Int(n) => Object::Int(*n),
            Self::Float(n) => Object::Float(*n),
            Self::Bool(b) => Object::Bool(*b),
            Self::Char(c) => Object::Char(*c),
            Self::Str(s) => Object::Str(s.clone().into())
        })
    }
}

impl Eval for Ident {
    fn eval(&self, interp: &mut Interpreter) -> Result<Object> {
        let object = interp.env.lookup(&self.0)?;
        Ok(object)
    }
}

impl Eval for Binary {
    fn eval(&self, interp: &mut Interpreter) -> Result<Object> {
        let lhs = interp.eval(self.lhs.as_ref())?;

        match self.op {
            BinOp::And => {
                return if lhs.is_truthy() {
                    interp.eval(self.rhs.as_ref())
                } else {
                    Ok(lhs)
                };
            }
            BinOp::Or => {
                return if lhs.is_truthy() {
                    Ok(lhs)
                } else {
                    interp.eval(self.rhs.as_ref())
                };
            }
            _ => {}
        }

        let rhs = interp.eval(self.rhs.as_ref())?;

        Ok(match self.op {
            BinOp::Mul => lhs.mul(&rhs)?,
            BinOp::Div => lhs.div(&rhs)?,
            BinOp::Mod => lhs.modulo(&rhs)?,

            BinOp::Add => lhs.add(&rhs)?,
            BinOp::Sub => lhs.sub(&rhs)?,

            BinOp::Lt => lhs.lt(&rhs)?.into(),
            BinOp::Le => lhs.le(&rhs)?.into(),
            BinOp::Gt => lhs.gt(&rhs)?.into(),
            BinOp::Ge => lhs.ge(&rhs)?.into(),

            BinOp::Is => lhs.is(&rhs).into(),
            BinOp::Eq => (lhs == rhs).into(),
            BinOp::Ne => (lhs != rhs).into(),

            BinOp::And | BinOp::Or => unreachable!(),
        })
    }
}

impl Eval for Unary {
    fn eval(&self, interp: &mut Interpreter) -> Result<Object> {
        let value = interp.eval(self.expr.as_ref())?;

        Ok(match self.op {
            UnOp::Not => value.not().into(),
            UnOp::Neg => value.neg()?,
        })
    }
}

impl Eval for Ternary {
    fn eval(&self, interp: &mut Interpreter) -> Result<Object> {
        if interp.eval(self.cond.as_ref())?.is_truthy() {
            interp.eval(self.then_branch.as_ref())
        } else {
            interp.eval(self.else_branch.as_ref())
        }
    }
}

impl Eval for Call {
    fn eval(&self, interp: &mut Interpreter) -> Result<Object> {
        let callee = interp.eval(self.callee.as_ref())?;
        let args = self.args
            .iter()
            .map(|arg| interp.eval(arg))
            .collect::<Result<Vec<_>>>()?;

        Ok(interp.call(callee, &args)?)
    }
}

impl Eval for Member {
    fn eval(&self, interp: &mut Interpreter) -> Result<Object> {
        let object = interp.eval(self.object.as_ref())?;
        let property = &self.property;

        if let Some(method) = interp.method_for(&object, property) {
            let bound = BoundMethod::new(object, Method::Native(method));
            return Ok(bound.into())
        }

        let member = match &object {
            Object::Module(module) => module
                .borrow()
                .lookup(property),
            Object::StructDef(def) => {
                if let Some(method) = def.method(property) {
                    Some(match method {
                        Method::Static(c) | Method::Instance(c) => c.into(),
                        Method::Native(native) => {
                            let receiver = Imm::clone(&def).into();
                            let method = Method::Native(native);
                            BoundMethod::new(receiver, method).into()
                        }
                    })
                } else {
                    None
                }
            }
            Object::Instance(instance) => {
                let receiver: Object = Imm::clone(&instance).into();
                let instance = instance.borrow();

                if let Some(field) = instance.field(property) {
                    Some(field)
                } else {
                    instance
                        .def()
                        .method(property)
                        .map(|m| BoundMethod::new(receiver, m).into())
                }
            }
            _ => return Err(Error::TypeError(
                format!("no property `{}` on {}", property.0, object.ty()),
            ).into()),
        };

        member.ok_or_else(|| Error::Undefined(property.to_string()).into())
    }
}

impl Eval for Index {
    fn eval(&self, interp: &mut Interpreter) -> Result<Object> {
        let object = interp.eval(self.object.as_ref())?;
        let key = interp.eval(self.key.as_ref())?;
        Ok(interp.index(object, key)?)
    }
}

impl Eval for Propagate {
    fn eval(&self, interp: &mut Interpreter) -> Result<Object> {
        let value = interp.eval(self.expr.as_ref())?;

        if value == Object::Nil {
            Err(Signal::Return(Object::Nil))
        } else {
            Ok(value)
        }
    }
}

impl Eval for List {
    fn eval(&self, interp: &mut Interpreter) -> Result<Object> {
        self.elems
            .iter()
            .map(|expr| interp.eval(expr))
            .collect::<Result<Vec<_>>>()
            .map(Object::from)
    }
}

impl Eval for Map {
    fn eval(&self, interp: &mut Interpreter) -> Result<Object> {
        let mut map = HashMap::new();

        for (k, v) in &self.entries {
            let k: MapKey = interp.eval(k)?.try_into()?;
            let v = interp.eval(v)?;
            map.insert(k, v);
        }

        Ok(map.into())
    }
}

impl Eval for axi_syntax::Closure {
    fn eval(&self, interp: &mut Interpreter) -> Result<Object> {
        let params = self.params
            .iter()
            .map(String::from)
            .collect();

        Ok(Closure::new(
            params,
            self.body.as_ref().clone(),
            interp.env.fork(),
        ).into())
    }
}
