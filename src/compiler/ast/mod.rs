use std::fmt::Display;

use thiserror::Error;

use crate::compiler::tokens::Token;

pub mod nodes;
pub mod parser;

#[derive(Error, Debug)]
pub struct ParserErrorWithContext {
    error: ParserError,
    line: usize,
    col: usize,
}

impl Display for ParserErrorWithContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.col, self.error)
    }
}

#[derive(Error, Debug)]
pub enum ParserError {
    #[error("Unexpected token {token:?}")]
    UnexpectedToken { token: Token },
}
