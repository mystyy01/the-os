use crate::config::ConfigError;
use crate::config::ConfigErrorKind;
use crate::config::executor::Executor;
use crate::config::parser::Parser;
use crate::{config::Config, error::LoaderError};
use alloc::string::String;

use crate::config::tokenizer::Tokenizer;

pub fn interpret(src: String) -> Result<Config, LoaderError> {
    let t = Tokenizer::new();
    let tokens = t.tokenize(src)?;
    let mut p = Parser::new();
    let program = p.parse(tokens)?;

    let mut e = Executor::new();
    let conf = e.execute(program)?;
    uefi::println!("{:#?}", conf);
    Ok(conf)
}
