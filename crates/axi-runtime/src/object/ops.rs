use std::cmp::Ordering;
use std::rc::Rc;
use crate::{Result, Object, Error};

// truthiness
impl Object {
    pub fn is_truthy(&self) -> bool {
        match self {
            Self::Nil => false,
            Self::Bool(b) => *b,
            _ => true,
        }
    }
}

macro_rules! impl_cmp_op {
    ($ident:ident, $op:literal, $check:ident) => {
        pub fn $ident(&self, other: &Self) -> Result<bool> {
            match self.cmp(other) {
                Ok(ord) => Ok(ord.$check()),
                Err(_) => Err(Error::invalid_binop(self.ty(), $op, other.ty())),
            }
        }
    };
}

// comparison
impl Object {
    pub fn cmp(&self, other: &Self) -> Result<Ordering> {
        Ok(match (self, other) {
            (Self::Int(a), Self::Int(b)) => a.cmp(b),
            (Self::Float(a), Self::Float(b)) => a.total_cmp(b),

            (Self::Int(a), Self::Float(b)) => (*a as f64).total_cmp(b),
            (Self::Float(a), Self::Int(b)) => (*b as f64).total_cmp(a),

            _ => return Err(Error::raise(
                format!("cannot compare {} and {}", self.ty(), other.ty()),
            )),
        })
    }

    impl_cmp_op!(lt, "<", is_lt);
    impl_cmp_op!(le, "<=", is_le);
    impl_cmp_op!(gt, ">", is_gt);
    impl_cmp_op!(ge, ">=", is_ge);
}

// arithmetic
impl Object {
    pub fn mul(&self, other: &Self) -> Result<Self> {
        Ok(match (self, other) {
            (Self::Int(a), Self::Int(b)) => (a * b).into(),
            (Self::Float(a), Self::Float(b)) => (a * b).into(),

            (Self::Int(a), Self::Float(b)) => ((*a as f64) * b).into(),
            (Self::Float(a), Self::Int(b)) => (a * (*b as f64)).into(),

            (Self::Str(a), b) => a.repeat(b.clone().try_into()?).into(),
            (a, Self::Str(b)) => b.repeat(a.clone().try_into()?).into(),

            _ => return Err(Error::invalid_binop(self.ty(), "*", other.ty())),
        })
    }

    pub fn div(&self, other: &Self) -> Result<Self> {
        Ok(match (self, other) {
            (Self::Int(a), Self::Int(b)) => a
                .checked_div(*b)
                .ok_or(Error::raise("/ by 0"))?
                .into(),
            (Self::Float(a), Self::Float(b)) => (a / b).into(),

            (Self::Int(a), Self::Float(b)) => ((*a as f64) / b).into(),
            (Self::Float(a), Self::Int(b)) => (a / (*b as f64)).into(),

            _ => return Err(Error::invalid_binop(self.ty(), "/", other.ty())),
        })
    }

    pub fn modulo(&self, other: &Self) -> Result<Self> {
        Ok(match (self, other) {
            (Self::Int(a), Self::Int(b)) => (a % b).into(),
            (Self::Float(a), Self::Float(b)) => (a % b).into(),

            (Self::Int(a), Self::Float(b)) => ((*a as f64) % b).into(),
            (Self::Float(a), Self::Int(b)) => (a % (*b as f64)).into(),

            _ => return Err(Error::invalid_binop(self.ty(), "%", other.ty())),
        })
    }

    pub fn add(&self, other: &Self) -> Result<Self> {
        Ok(match (self, other) {
            (Self::Int(a), Self::Int(b)) => (a + b).into(),
            (Self::Float(a), Self::Float(b)) => (a + b).into(),

            (Self::Int(a), Self::Float(b)) => ((*a as f64) + b).into(),
            (Self::Float(a), Self::Int(b)) => (a + (*b as f64)).into(),

            (Self::Str(a), Self::Str(b)) => format!("{a}{b}").into(),

            _ => return Err(Error::invalid_binop(self.ty(), "+", other.ty())),
        })
    }

    pub fn sub(&self, other: &Self) -> Result<Self> {
        Ok(match (self, other) {
            (Self::Int(a), Self::Int(b)) => (a - b).into(),
            (Self::Float(a), Self::Float(b)) => (a - b).into(),

            (Self::Int(a), Self::Float(b)) => ((*a as f64) - b).into(),
            (Self::Float(a), Self::Int(b)) => (a - (*b as f64)).into(),

            _ => return Err(Error::invalid_binop(self.ty(), "-", other.ty())),
        })
    }
}

// unary
impl Object {
    pub fn not(&self) -> bool {
        !self.is_truthy()
    }

    pub fn neg(&self) -> Result<Self> {
        Ok(match self {
            Self::Int(n) => (-n).into(),
            Self::Float(n) => (-n).into(),

            _ => return Err(Error::invalid_unop("-", self.ty())),
        })
    }
}

// reference equality
impl Object {
    pub fn is(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Nil, Self::Nil) => true,
            (Self::Int(a), Self::Int(b)) => a == b,
            (Self::Float(a), Self::Float(b)) => a == b,
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::Char(a), Self::Char(b)) => a == b,
            (Self::Str(a), Self::Str(b)) => Rc::ptr_eq(a, b),
            (Self::List(a), Self::List(b)) => Rc::ptr_eq(a, b),
            (Self::Native(a), Self::Native(b)) => Rc::ptr_eq(a, b),

            (Self::Closure(a), Self::Closure(b)) => Rc::ptr_eq(a, b),
            (Self::Module(a), Self::Module(b)) => Rc::ptr_eq(a, b),
            (Self::BoundMethod(a), Self::BoundMethod(b)) => Rc::ptr_eq(a, b),
            (Self::StructDef(a), Self::StructDef(b)) => Rc::ptr_eq(a, b),
            (Self::Instance(a), Self::Instance(b)) => Rc::ptr_eq(a, b),

            _ => false,
        }
    }
}

// equality
impl PartialEq for Object {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Nil, Self::Nil) => true,

            (Self::Int(a), Self::Int(b)) => a == b,
            (Self::Float(a), Self::Float(b)) => a == b,

            (Self::Int(a), Self::Float(b)) => b.total_cmp(&(*a as f64)).is_eq(),
            (Self::Float(a), Self::Int(b)) => a.total_cmp(&(*b as f64)).is_eq(),

            (Self::Bool(a), Self::Bool(b)) => a == b,

            (Self::Char(a), Self::Char(b)) => a == b,

            (Self::Str(a), Self::Str(b)) => a == b,

            (Self::List(a), Self::List(b)) => *a.borrow() == *b.borrow(),

            _ => false,
        }
    }
}

mod protocol {
    use crate::{Error, MapKey, Object, Result};

    // show
    impl Object {
        pub fn show(&self) -> String {
            match self {
                // unquote chars and strs
                Self::Char(c) => c.to_string(),
                Self::Str(s) => s.to_string(),
                _ => self.to_string(),
            }
        }
    }

    // index access
    impl Object {
        pub fn index(&self, key: Object) -> Result<Object> {
            match self {
                Self::Str(s) => {
                    let index: usize = key.try_into()?;

                    if let Some(c) = s.chars().nth(index) {
                        Ok(c.into())
                    } else {
                        Err(Error::index_out_of_bounds(index, s.chars().count()))
                    }
                }
                Self::List(list) => {
                    let index: usize = key.try_into()?;
                    let list = list.borrow();

                    if let Some(value) = list.get(index).cloned() {
                        Ok(value)
                    } else {
                        Err(Error::index_out_of_bounds(index, list.len()))
                    }
                }
                Self::Map(map) => {
                    let key: MapKey = key.try_into()?;
                    let map = map.borrow();

                    if let Some(value) = map.get(&key).cloned() {
                        Ok(value)
                    } else {
                        Err(Error::raise(format!("no entry for key {} in map", key)))
                    }
                }
                _ => Err(Error::raise(format!("{} is not indexable", self.ty()))),
            }
        }

        pub fn index_set(&mut self, key: Object, value: Object) -> Result<()> {
            match self {
                Self::List(list) => {
                    let index: usize = key.try_into()?;
                    let mut list = list.borrow_mut();

                    if let Some(old) = list.get_mut(index) {
                        *old = value;
                        Ok(())
                    } else {
                        Err(Error::index_out_of_bounds(index, list.len()))
                    }
                }
                Self::Map(map) => {
                    let key: MapKey = key.try_into()?;
                    let mut map = map.borrow_mut();

                    if let Some(old) = map.get_mut(&key) {
                        *old = value;
                        Ok(())
                    } else {
                        Err(Error::raise(format!("no entry for key {} in map", key)))
                    }
                }
                _ => Err(Error::raise(format!("{} does not support indexed assignment", self.ty()))),
            }
        }
    }

    // iteration
    impl Object {
        pub fn iter(&self) -> Result<Vec<Object>> {
            Ok(match self {
                Self::Str(s) => s.chars().map(Object::Char).collect(),
                Self::List(l) => l.borrow().clone(),
                _ => return Err(Error::raise(format!("{} is not iterable", self.ty()))),
            })
        }
    }
}
