use crate::{Imm, NativeMethod, Object};
use crate::object::Closure;

#[derive(Debug, Clone)]
pub(crate) enum Method {
    Instance(Imm<Closure>),
    Static(Imm<Closure>),
    Native(NativeMethod),
}


#[derive(Debug)]
pub(crate) struct BoundMethod {
    receiver: Object,
    method: Method,
}

impl BoundMethod {
    pub(crate) fn new(receiver: Object, method: Method) -> Self {
        Self { receiver, method }
    }

    pub(crate) fn receiver(&self) -> Object {
        self.receiver.clone()
    }

    pub(crate) fn method(&self) -> Method {
        self.method.clone()
    }
}
