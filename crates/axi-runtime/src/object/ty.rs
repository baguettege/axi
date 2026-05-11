use std::fmt::{Display, Formatter};
use crate::Object;

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Type {
    Nil,
    Int,
    Float,
    Bool,
    Char,
    Str,
    List,
    Map,
    Native(&'static str),

    Closure,
    NativeFn,
    Module,
    BoundMethod,
    StructDef(String),
    Instance(String),
}

impl Display for Type {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self {
            Self::Nil => "nil",
            Self::Int => "int",
            Self::Float => "float",
            Self::Bool => "bool",
            Self::Char => "char",
            Self::Str => "str",
            Self::List => "list",
            Self::Map => "map",
            Self::Native(ty) => ty,

            Self::Closure => "closure",
            Self::NativeFn => "native_fn",
            Self::Module => "module",
            Self::BoundMethod => "bound_method",
            Self::StructDef(ty) => ty,
            Self::Instance(ty) => ty,
        })
    }
}

impl Object {
    pub fn ty(&self) -> Type {
        match self {
            Self::Nil => Type::Nil,
            Self::Int(_) => Type::Int,
            Self::Float(_) => Type::Float,
            Self::Bool(_) => Type::Bool,
            Self::Char(_) => Type::Char,
            Self::Str(_) => Type::Str,
            Self::List(_) => Type::List,
            Self::Map(_) => Type::Map,
            Self::Native(n) => Type::Native(n.borrow().dyn_ty()),

            Self::Closure(_) => Type::Closure,
            Self::NativeFn(_) => Type::NativeFn,
            Self::Module(_) => Type::Module,
            Self::BoundMethod(_) => Type::BoundMethod,
            Self::StructDef(def) => Type::StructDef(def.ident().to_string()),
            Self::Instance(inst) => Type::Instance(inst.borrow().def().ident().to_string()),
        }
    }
}
