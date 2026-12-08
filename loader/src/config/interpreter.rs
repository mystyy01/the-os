use core::time::Duration;

use alloc::string::String;
use uefi::boot;

use crate::config::ConfigError;
use crate::config::ConfigErrorKind;
use crate::config::tokenizer;
use crate::{config::Config, error::LoaderError};

use crate::config::tokenizer::Tokenizer;

pub fn interpret(src: String) -> Result<Config, LoaderError> {
    let t = Tokenizer::new();
    let tokens = t.tokenize(src)?;
    for token in tokens {
        uefi::println!("{}", token);
    }
    Err(LoaderError::from(ConfigError {
        line: 0,
        col: 0,
        kind: ConfigErrorKind::UnterminatedString,
    }))
}
