pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("unexpected eof")]
    UnexpectedEof,
    #[error("unexpected char `{0}`")]
    UnexpectedChar(char),
    
    #[error("invalid int: {0}")]
    InvalidInt(String),
    #[error("invalid float: {0}")]
    InvalidFloat(String),
}
