use std::collections::HashMap;
use std::fmt::{Display, Formatter, Result};
use crate::{MapKey, Mut, NativeFn, Object};
use crate::object::{BoundMethod, Closure, Instance, Module, StructDef};

fn fmt_list(list: &Mut<Vec<Object>>, f: &mut Formatter) -> Result {
    let items = list
        .borrow()
        .iter()
        .map(Object::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    write!(f, "[{items}]")
}

fn fmt_map(map: &Mut<HashMap<MapKey, Object>>, f: &mut Formatter) -> Result {
    let entries = map
        .borrow()
        .iter()
        .map(|(k, v)| format!("{k}: {v}"))
        .collect::<Vec<_>>()
        .join(", ");
    write!(f, "{{ {entries} }}")
}

impl Display for Object {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Nil => write!(f, "nil"),
            Self::Int(n) => write!(f, "{n}"),
            Self::Float(n) => write!(f, "{n}"),
            Self::Bool(b) => write!(f, "{b}"),
            Self::Char(c) => write!(f, "'{c}'"),
            Self::Str(s) => write!(f, "\"{s}\""),
            Self::List(l) => fmt_list(l, f),
            Self::Map(m) => fmt_map(m, f),
            Self::Native(n) => write!(f, "{}", n.borrow()),

            Self::Closure(c) => write!(f, "{c}"),
            Self::NativeFn(n) => write!(f, "{n}"),
            Self::Module(m) => write!(f, "{}", m.borrow()),
            Self::BoundMethod(b) => write!(f, "{b}"),
            Self::StructDef(s) => write!(f, "{s}"),
            Self::Instance(i) => write!(f, "{}", i.borrow()),
        }
    }
}

impl Display for Closure {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "|{}|", self.params().join(", "))
    }
}

impl Display for NativeFn {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "<native_fn::{}>", self.ident)
    }
}

impl Display for Module {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "<module>")
    }
}

impl Display for BoundMethod {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "<bound_method>")
    }
}

impl Display for StructDef {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}({})", self.ident(), self.fields().join(", "))
    }
}

impl Display for Instance {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let fields = self
            .fields()
            .iter()
            .map(|(k, v)| format!("{k}: {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        write!(f, "{}({})", self.def().ident(), fields)
    }
}
