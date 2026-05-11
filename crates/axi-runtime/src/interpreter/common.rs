use axi_syntax::{Block, Body};
use crate::env::Env;
use crate::interpreter::{Eval, Exec, Interpreter};
use crate::interpreter::signal::Result;
use crate::Object;

impl Interpreter<'_> {
    pub(super) fn with_scope<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut Self) -> R,
    {
        let _guard = self.env.enter_scope();
        f(self)
    }

    pub(super) fn with_env<F, R>(&mut self, env: Env, f: F) -> R
    where
        F: FnOnce(&mut Self) -> R,
    {
        let prev = std::mem::replace(&mut self.env, env);
        let result = f(self);

        self.env = prev;
        result
    }
}

impl Exec for Block {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        for stmt in &self.0 {
            interp.exec(stmt)?;
        }

        Ok(())
    }
}

impl Eval for Body {
    fn eval(&self, interp: &mut Interpreter) -> Result<Object> {
        match self {
            Self::Expr(expr) => interp.eval(expr),
            Self::Block(block) => {
                interp.exec(block)?;
                Ok(Object::Nil)
            }
        }
    }
}
