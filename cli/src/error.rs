use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Interface error: {0}")]
    RustyLine(#[from] rustyline::error::ReadlineError),
    #[error("Library error: {0}")]
    Lib(#[from] lib::error::Errno),
    #[error("Parse error")]
    InvalidParse,
}