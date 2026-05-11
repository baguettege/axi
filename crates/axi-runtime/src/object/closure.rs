use crate::env::Env;
use axi_syntax::Body;

#[derive(Debug)]
pub(crate) struct Closure {
    params: Vec<String>,
    body: Body,
    env: Env,
}

impl Closure {
    pub(crate) fn new(params: Vec<String>, body: Body, env: Env) -> Self {
        Self { params, body, env }
    }

    pub(crate) fn params(&self) -> &[String] {
        &self.params
    }

    pub(crate) fn body(&self) -> &Body {
        &self.body
    }

    pub(crate) fn env(&self) -> &Env {
        &self.env
    }
}
