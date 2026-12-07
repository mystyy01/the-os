use core::{error, fmt::Formatter};

use crate::config::parser;
use alloc::{
    fmt,
    string::{String, ToString},
};
use uefi::prelude::*;

pub enum LoaderError {
    Uefi(uefi::Error),
    Fs(uefi::fs::Error),
    Parse(parser::ParseError),
}

impl LoaderError {
    pub fn status(&self) -> Status {
        match self {
            LoaderError::Uefi(e) => e.status(),
            LoaderError::Fs(e) => match e {
                uefi::fs::Error::Io(io) => io.uefi_error.status(),
                uefi::fs::Error::Path(_) => Status::INVALID_PARAMETER,
                uefi::fs::Error::Utf8Encoding(_) => Status::LOAD_ERROR,
            },
            LoaderError::Parse(_) => Status::LOAD_ERROR,
        }
    }
}

impl core::fmt::Display for LoaderError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            LoaderError::Uefi(e) => write!(f, "UEFI Error: {}: {:?}", e.status(), e.data()),
            LoaderError::Fs(e) => match e {
                uefi::fs::Error::Io(io) => {
                    write!(f, "FS Error for path: {}: {}", io.path, io.context)
                }
                uefi::fs::Error::Path(path) => write!(f, "FS Error: {}", path),
                uefi::fs::Error::Utf8Encoding(u) => write!(f, "FS Error: {}", u),
            },
            LoaderError::Parse(e) => {
                write!(f, "Config Parse Error: line: {}, col: {}", e.line, e.col)
            }
        }
    }
}

impl From<uefi::Error> for LoaderError {
    fn from(e: uefi::Error) -> Self {
        LoaderError::Uefi(e)
    }
}

impl From<uefi::fs::Error> for LoaderError {
    fn from(e: uefi::fs::Error) -> Self {
        LoaderError::Fs(e)
    }
}

impl From<parser::ParseError> for LoaderError {
    fn from(e: parser::ParseError) -> Self {
        LoaderError::Parse(e)
    }
}
