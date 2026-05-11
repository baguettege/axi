pub use axi_lexer::Error as LexError;
pub use axi_parser::Error as ParseError;
use axi_syntax::Program;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Lex(#[from] LexError),
    #[error(transparent)]
    Parse(#[from] ParseError),
}

pub fn parse(input: &str) -> Result<Program, Error> {
    let tokens = axi_lexer::lex(input)?;
    let program = axi_parser::parse(&tokens)?;
    Ok(program)
}
