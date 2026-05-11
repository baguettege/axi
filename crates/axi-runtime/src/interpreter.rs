mod setup;
mod signal;
mod stmt;
mod expr;
mod call;
mod common;
mod runtime;
mod methods;
mod ops;

pub use methods::MethodProvider;
pub use setup::{Loader, Setup};

use crate::env::{Bindings, Env};
use crate::interpreter::signal::Result;
use crate::{Error, Object};
use axi_syntax::Program;

pub fn run(
    program: &Program,
    loaders: &[Loader],
    methods: &impl MethodProvider,
) -> crate::Result<()> {
    Interpreter::new(loaders, methods).run(program)
}

trait Eval {
    fn eval(&self, interp: &mut Interpreter) -> Result<Object>;
}

trait Exec {
    fn exec(&self, interp: &mut Interpreter) -> Result<()>;
}

struct Interpreter<'a> {
    env: Env,
    methods: &'a dyn MethodProvider,
}

impl<'a> Interpreter<'a> {
    fn new(loaders: &[Loader], methods: &'a impl MethodProvider) -> Self {
        let mut globals = Bindings::new();
        let mut setup = Setup::new(&mut globals);

        for loader in loaders {
            loader(&mut setup);
        }

        Self { env: Env::new(globals), methods }
    }

    fn run(mut self, program: &Program) -> crate::Result<()> {
        self.exec(program).map_err(Error::from)
    }
}

impl Interpreter<'_> {
    fn exec(&mut self, node: &impl Exec) -> Result<()> {
        node.exec(self)
    }

    fn eval(&mut self, node: &impl Eval) -> Result<Object> {
        node.eval(self)
    }
}

impl Exec for Program {
    fn exec(&self, interp: &mut Interpreter) -> Result<()> {
        interp.with_env(interp.env.child(), |interp| {
            for stmt in &self.0 {
                interp.exec(stmt)?;
            }

            Ok(())
        })
    }
}
