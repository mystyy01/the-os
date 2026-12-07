use alloc::string::String;

use crate::{config::Config, error::LoaderError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub col: usize,
}

pub fn parse(src: String) -> Result<Config, LoaderError> {
    Err(LoaderError::from(ParseError { line: 0, col: 0 }))
}
