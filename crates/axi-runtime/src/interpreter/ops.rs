use crate::interpreter::Interpreter;
use crate::{Result, Object};

// show
impl Interpreter<'_> {
    pub(super) fn show(&mut self, object: Object) -> Result<String> {
        if matches!(object, Object::Instance(_) | Object::Native(_)) {
            self.call_method(object, "__show__", &[])?.try_into()
        } else {
            Ok(object.show())
        }
    }
}

// index access
impl Interpreter<'_> {
    pub(super) fn index(&mut self, object: Object, key: Object) -> Result<Object> {
        if matches!(object, Object::Instance(_) | Object::Native(_)) {
            self.call_method(object, "__index__", &[key])
        } else {
            Ok(object.index(key)?)
        }
    }

    pub(super) fn index_set(
        &mut self,
        mut object: Object,
        key: Object,
        value: Object,
    ) -> Result<()> {
        Ok(if matches!(object, Object::Instance(_) | Object::Native(_)) {
            self.call_method(object, "__index_set__", &[key, value])?;
        } else {
            object.index_set(key, value)?
        })
    }
}

// iteration
impl Interpreter<'_> {
    pub(super) fn iter(&mut self, object: Object) -> Result<Vec<Object>> {
        Ok(if matches!(object, Object::Instance(_) | Object::Native(_)) {
            self.call_method(object, "__iter__", &[])?.try_into()?
        } else {
            object.iter()?
        })
    }
}
