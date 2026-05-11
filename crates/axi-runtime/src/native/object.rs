use crate::{Error, NativeMethod, Result};
use std::any::Any;
use std::fmt::{Debug, Display};

pub trait NativeObject: Any + Display + Debug {
    fn static_ty() -> &'static str where Self: Sized;
    fn dyn_ty(&self) -> &'static str;

    fn methods(&self) -> &'static [NativeMethod];
}

impl dyn NativeObject {
    pub fn downcast_ref<T: NativeObject>(&self) -> Result<&T> {
        let expected = T::static_ty();
        let got = self.dyn_ty();

        (self as &dyn Any)
            .downcast_ref()
            .ok_or_else(|| Error::type_mismatch(expected, got))
    }

    pub fn downcast_mut<T: NativeObject>(&mut self) -> Result<&mut T> {
        let expected = T::static_ty();
        let got = self.dyn_ty();

        (self as &mut dyn Any)
            .downcast_mut()
            .ok_or_else(|| Error::type_mismatch(expected, got))
    }
}

#[macro_export]
macro_rules! impl_native_object {
    ($ty:ty, $ty_name:literal $(, $method:expr)* $(,)?) => {
        impl $crate::native::NativeObject for $ty {
            fn static_ty() -> &'static str where Self: Sized {
                const { $ty_name }
            }

            fn dyn_ty(&self) -> &'static str {
                const { $ty_name }
            }

            fn methods(&self) -> &'static [$crate::native::MethodDef] {
                const { &[$($method),*] }
            }
        }
    };
}
