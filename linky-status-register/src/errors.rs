use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum StatusRegisterError {
    #[error("Invalid hex string: {0}")]
    InvalidHex(String),
    #[error("Invalid decimal string: {0}")]
    InvalidDecimal(String),
    #[error("Empty input string")]
    EmptyInput,
}
