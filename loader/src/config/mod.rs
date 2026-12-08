use crate::{config::executor::FileRef, error::LoaderError};
use alloc::string::String;
use alloc::vec::Vec;
use uefi::{prelude::*, println};

pub mod config_functions;
pub mod executor;
pub mod interpreter;
pub mod parser;
pub mod tokenizer;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigErrorKind {
    UnexpectedChar(char),
    UnterminatedString,
    UnexpectedToken,
    UnknownFunction(String),
    WrongArgCount,
    WrongArgType,
    NoKernel,
    DuplicateCall(String),
    EmptyPath,
    EmptyPartition,
    EmptyName,
    Eof,
    InvalidPartitionGuid,
    PartitionNotFound(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigError {
    pub line: usize,
    pub col: usize,
    pub kind: ConfigErrorKind,
}

impl ConfigError {
    pub fn new(kind: ConfigErrorKind, line: usize, col: usize) -> Self {
        return ConfigError { line, col, kind };
    }
}

#[derive(Default, Debug)]
pub struct Config {
    pub name: Option<String>,
    pub kernel: Option<executor::FileRef>,
    pub modules: Vec<executor::FileRef>,
}

pub fn load_config() -> Result<Config, LoaderError> {
    let mut fs = uefi::fs::FileSystem::new(uefi::boot::get_image_file_system(
        uefi::boot::image_handle(),
    )?);

    let conf_src: String = fs.read_to_string(cstr16!("\\the-os\\boot.cfg"))?;

    println!("{}", conf_src);

    let config = interpreter::interpret(conf_src)?;

    Ok(config)
}
