macro_rules! impl_try_from {
    ($target:ty, $ty:expr, $pat:pat => $expr:expr $(,)?) => {
        impl TryFrom<Object> for $target {
            type Error = $crate::Error;

            fn try_from(object: Object) -> Result<Self, Self::Error> {
                match object {
                    $pat => Ok($expr),
                    _ => Err($crate::Error::type_mismatch($ty, object.ty())),
                }
            }
        }
    };
}

mod nil {
    use crate::{Object, Type};

    impl_try_from!((), Type::Nil, Object::Nil => ());
}

mod int {
    use crate::{Object, Type};

    macro_rules! impl_try_from_int_infallible {
        ($($ty:ty),* $(,)?) => {
            $( impl_try_from!($ty, Type::Int, Object::Int(n) => n as $ty); )*
        };
    }

    macro_rules! impl_try_from_int_fallible {
        ($($ty:ty),* $(,)?) => {
            $(
                impl TryFrom<Object> for $ty {
                    type Error = $crate::Error;

                    fn try_from(object: Object) -> Result<Self, Self::Error> {
                        use $crate::Error;

                        if let Object::Int(n) = object {
                            n.try_into().map_err(|e| Error::raise(format!("{e}")))
                        } else {
                            Err(Error::type_mismatch(Type::Int, object.ty()))
                        }
                    }
                }
            )*
        };
    }

    impl_try_from_int_infallible!(
        i64, i128,
        u64, u128,
    );
    impl_try_from_int_fallible!(
        isize, i32, i16, i8,
        usize, u32, u16, u8,
    );
}

mod float {
    use crate::{Object, Type};

    impl_try_from!(f64, Type::Float, Object::Float(n) => n);
    impl_try_from!(f32, Type::Float, Object::Float(n) => n as f32);
}

mod bool {
    use crate::{Object, Type};

    impl_try_from!(bool, Type::Bool, Object::Bool(b) => b);
}

mod char {
    use crate::{Object, Type};

    impl_try_from!(char, Type::Char, Object::Char(c) => c);
}

mod str {
    use crate::{Imm, Object, Type};

    impl_try_from!(
        Imm<String>,
        Type::Str,
        Object::Str(s) => s,
    );
    impl_try_from!(
        String,
        Type::Str,
        Object::Str(s) => s.as_ref().clone(),
    );
}

mod list {
    use crate::{Mut, Object, Type};

    impl_try_from!(
        Mut<Vec<Object>>,
        Type::List,
        Object::List(list) => list,
    );
    impl_try_from!(
        Vec<Object>,
        Type::List,
        Object::List(list) => list.borrow().clone(),
    );
}

mod map {
    use crate::{Error, MapKey, Mut, Object, Type};
    use std::collections::HashMap;

    impl_try_from!(
        Mut<HashMap<MapKey, Object>>,
        Type::Map,
        Object::Map(map) => map,
    );
    impl_try_from!(
        HashMap<MapKey, Object>,
        Type::Map,
        Object::Map(map) => map.borrow().clone(),
    );

    impl TryFrom<Object> for MapKey {
        type Error = Error;

        fn try_from(object: Object) -> Result<Self, Self::Error> {
            Ok(match object {
                Object::Nil => Self::Nil,
                Object::Int(n) => Self::Int(n),
                Object::Bool(b) => Self::Bool(b),
                Object::Char(c) => Self::Char(c),
                Object::Str(s) => Self::Str(s.as_ref().clone()),

                _ => return Err(Error::raise(
                    format!("{} cannot be used as a map key", object.ty()),
                ))
            })
        }
    }
}

mod native {
    use crate::{Mut, NativeObject, Object, Type};

    impl_try_from!(
        Mut<dyn NativeObject>,
        Type::Native("native"),
        Object::Native(native) => native,
    );
}

mod closure {
    use crate::object::Closure;
    use crate::{Imm, Object, Type};

    impl_try_from!(
        Imm<Closure>,
        Type::Closure,
        Object::Closure(closure) => closure,
    );
}

mod native_fn {
    use crate::{NativeFn, Object, Type};

    impl_try_from!(
        NativeFn,
        Type::NativeFn,
        Object::NativeFn(native) => native,
    );
}

mod module {
    use crate::object::Module;
    use crate::{Mut, Object, Type};

    impl_try_from!(
        Mut<Module>,
        Type::Module,
        Object::Module(module) => module,
    );
}

mod bound_method {
    use crate::object::BoundMethod;
    use crate::{Imm, Object, Type};

    impl_try_from!(
        Imm<BoundMethod>,
        Type::BoundMethod,
        Object::BoundMethod(bound) => bound,
    );
}

mod struct_def {
    use crate::object::StructDef;
    use crate::{Imm, Object, Type};

    impl_try_from!(
        Imm<StructDef>,
        Type::StructDef("struct_def".to_string()),
        Object::StructDef(def) => def,
    );
}

mod instance {
    use crate::object::Instance;
    use crate::{Mut, Object, Type};

    impl_try_from!(
        Mut<Instance>,
        Type::Instance("instance".to_string()),
        Object::Instance(instance) => instance,
    );
}
