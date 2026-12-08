use core::{
    error,
    fmt::{Formatter, write},
};

use crate::config::{self, ConfigError, ConfigErrorKind};
use alloc::{
    boxed::Box,
    fmt,
    string::{String, ToString},
};
use uefi::prelude::*;

pub type BoxedError = Box<dyn core::error::Error + Send + Sync + 'static>;

pub enum LoaderError {
    Uefi(uefi::Error),
    Fs(uefi::fs::Error),
    Config(config::ConfigError),
    Ext4(ext4_view::Ext4Error),
    InvalidElf,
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
            LoaderError::Config(_) => Status::LOAD_ERROR,
            LoaderError::Ext4(_) => Status::LOAD_ERROR,
            LoaderError::InvalidElf => Status::LOAD_ERROR,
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
            LoaderError::Ext4(e) => write!(f, "Ext4 Error: {}", e),
            LoaderError::InvalidElf => write!(f, "ELF Error: Invalid ELF"),
            LoaderError::Config(e) => {
                let mut reason = String::new();
                match &e.kind {
                    ConfigErrorKind::UnexpectedChar(c) => {
                        write(&mut reason, format_args!("Unexpected char: {}", c))?;
                    }
                    ConfigErrorKind::UnterminatedString => {
                        reason = String::from("Unterminated string");
                    }
                    ConfigErrorKind::UnexpectedToken => {
                        reason = String::from("Unexpected token");
                    }
                    ConfigErrorKind::UnknownFunction(function) => {
                        write(&mut reason, format_args!("Unknown function: {}", function))?;
                    }
                    ConfigErrorKind::WrongArgCount => {
                        reason = String::from("Wrong argument count");
                    }
                    ConfigErrorKind::WrongArgType => {
                        reason = String::from("Wrong argument type");
                    }
                    ConfigErrorKind::NoKernel => {
                        reason = String::from("No valid kernel path");
                    }
                    ConfigErrorKind::DuplicateCall(call) => {
                        write(
                            &mut reason,
                            format_args!("Duplicate call of single-call function: {}", call),
                        )?;
                    }
                    ConfigErrorKind::EmptyPath => {
                        reason = String::from("Empty path");
                    }
                    ConfigErrorKind::EmptyPartition => {
                        reason = String::from("Empty partition");
                    }
                    ConfigErrorKind::EmptyName => {
                        reason = String::from("Empty name");
                    }
                    ConfigErrorKind::Eof => {
                        reason = String::from("Unexpected EOF");
                    }
                    ConfigErrorKind::InvalidPartitionGuid => {
                        reason = String::from("Invalid partition GUID");
                    }
                    ConfigErrorKind::PartitionNotFound(parti) => {
                        write(&mut reason, format_args!("Partition not found: {}", parti))?;
                    }
                    _ => {
                        reason = String::from("Unknown error");
                    }
                }
                if e.line == 0 && e.col == 0 {
                    write!(f, "Config Error: {}", reason)
                } else {
                    write!(
                        f,
                        "Config Error: line: {}, col: {}. {}",
                        e.line, e.col, reason
                    )
                }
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

impl From<config::ConfigError> for LoaderError {
    fn from(e: config::ConfigError) -> Self {
        LoaderError::Config(e)
    }
}

impl From<ext4_view::Ext4Error> for LoaderError {
    fn from(e: ext4_view::Ext4Error) -> Self {
        LoaderError::Ext4(e)
    }
}
