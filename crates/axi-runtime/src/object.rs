mod map;
mod convert;
mod display;
mod closure;
mod module;
mod method;
mod structs;
mod ty;
mod ops;

pub use map::MapKey;
pub use ty::Type;

pub(crate) use closure::Closure;
pub(crate) use module::Module;
pub(crate) use method::{Method, BoundMethod};
pub(crate) use structs::{StructDef, Instance};

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use crate::{NativeFn, NativeObject};

pub type Imm<T> = Rc<T>;
pub type Mut<T> = Rc<RefCell<T>>;

#[non_exhaustive]
#[allow(private_interfaces)]
#[derive(Debug, Clone)]
pub enum Object {
    // public-facing variants
    Nil,
    Int(i64),
    Float(f64),
    Bool(bool),
    Char(char),
    Str(Imm<String>),
    List(Mut<Vec<Object>>),
    Map(Mut<HashMap<MapKey, Object>>),
    Native(Mut<dyn NativeObject>),

    // runtime-internal variants
    Closure(Imm<Closure>),
    NativeFn(NativeFn),
    Module(Mut<Module>),
    BoundMethod(Imm<BoundMethod>),
    StructDef(Imm<StructDef>),
    Instance(Mut<Instance>),
}
