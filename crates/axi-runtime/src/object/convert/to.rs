macro_rules! impl_from {
    ($ty:ty, $value:ident => $expr:expr) => {
        impl From<$ty> for $crate::Object {
            fn from($value: $ty) -> Self {
                $expr
            }
        }
    };
}

macro_rules! imm {
    ($expr:expr) => {
        std::rc::Rc::new($expr)
    };
}

macro_rules! mut_ {
    ($expr:expr) => {
        std::rc::Rc::new(
            std::cell::RefCell::new($expr),
        )
    };
}

mod nil {
    impl_from!((), _val => Self::Nil);
}

mod int {
    use crate::{Error, Object};

    macro_rules! impl_from_int {
        ($($ty:ty),* $(,)?) => {
            $( impl_from!($ty, n => Self::Int(n as i64)); )*
        };
    }

    macro_rules! impl_try_from_int {
        ($($ty:ty),* $(,)?) => {
            $(
                impl TryFrom<$ty> for Object {
                    type Error = Error;

                    fn try_from(n: $ty) -> Result<Self, Self::Error> {
                        let n: i64 = n.try_into().map_err(|e| Error::raise(format!("{e}")))?;
                        Ok(Self::Int(n))
                    }
                }
            )*
        };
    }

    impl_from_int!(
        i8, i16, i32, i64, isize,
        u8, u16, u32,
    );
    impl_try_from_int!(
        i128,
        u64, u128, usize,
    );
}

mod float {
    impl_from!(f64, n => Self::Float(n));
    impl_from!(f32, n => (n as f64).into());
}

mod bool {
    impl_from!(bool, b => Self::Bool(b));
}

mod char {
    impl_from!(char, c => Self::Char(c));
}

mod str {
    use crate::Imm;

    impl_from!(Imm<String>, s => Self::Str(s));
    impl_from!(String, s => imm!(s).into());
    impl_from!(&String, s => s.clone().into());
    impl_from!(&str, s => s.to_string().into());
}

mod list {
    use crate::{Mut, Object};

    impl_from!(Mut<Vec<Object>>, list => Self::List(list));
    impl_from!(Vec<Object>, list => mut_!(list).into());
    impl_from!(&[Object], list => list.to_vec().into());
}

mod map {
    use crate::{MapKey, Mut, Object};
    use std::collections::HashMap;

    impl_from!(Mut<HashMap<MapKey, Object>>, map => Self::Map(map));
    impl_from!(HashMap<MapKey, Object>, map => mut_!(map).into());

    impl From<MapKey> for Object {
        fn from(key: MapKey) -> Self {
            match key {
                MapKey::Nil => Self::Nil,
                MapKey::Int(n) => Self::Int(n),
                MapKey::Bool(b) => Self::Bool(b),
                MapKey::Char(c) => Self::Char(c),
                MapKey::Str(s) => Self::Str(imm!(s)),
            }
        }
    }
}

mod native {
    use crate::{Mut, NativeObject, Object};

    impl_from!(Mut<dyn NativeObject>, object => Self::Native(object));

    impl<T: NativeObject> From<T> for Object {
        fn from(object: T) -> Self {
            Self::Native(mut_!(object))
        }
    }
}

mod closure {
    use crate::{Closure, Imm};

    impl_from!(Imm<Closure>, closure => Self::Closure(closure));
    impl_from!(Closure, closure => imm!(closure).into());
}

mod native_fn {
    use crate::NativeFn;

    impl_from!(NativeFn, native => Self::NativeFn(native));
}

mod module {
    use crate::{Module, Mut};

    impl_from!(Mut<Module>, module => Self::Module(module));
    impl_from!(Module, module => mut_!(module).into());
}

mod bound_method {
    use crate::{BoundMethod, Imm};

    impl_from!(Imm<BoundMethod>, bound => Self::BoundMethod(bound));
    impl_from!(BoundMethod, bound => imm!(bound).into());
}

mod struct_def {
    use crate::{Imm, StructDef};

    impl_from!(Imm<StructDef>, def => Self::StructDef(def));
    impl_from!(StructDef, def => imm!(def).into());
}

mod instance {
    use crate::{Instance, Mut};

    impl_from!(Mut<Instance>, instance => Self::Instance(instance));
    impl_from!(Instance, instance => mut_!(instance).into());
}
