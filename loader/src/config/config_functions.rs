use crate::config::Config;
use crate::config::ConfigError;
use crate::config::ConfigErrorKind::{EmptyName, EmptyPartition, EmptyPath, InvalidPartitionGuid};
use crate::config::executor::FileRef;
use crate::config::executor::PartRef;
use crate::config::executor::{Value, ValueType};
use alloc::string::String;
use alloc::vec::Vec;

pub struct Builtin {
    pub name: &'static str,
    pub args: &'static [ValueType],
    pub func: fn(&mut Config, Vec<Value>) -> Result<Value, ConfigError>,
    pub single_call: bool,
}

pub const BUILTINS: &[Builtin] = &[
    Builtin {
        name: "name",
        args: &[ValueType::Str],
        func: config_name,
        single_call: true,
    },
    Builtin {
        name: "partition",
        args: &[ValueType::Str],
        func: config_partition,
        single_call: false,
    },
    Builtin {
        name: "fs_uuid",
        args: &[ValueType::Str],
        func: config_fs_uuid,
        single_call: false,
    },
    Builtin {
        name: "kernel",
        args: &[ValueType::Partition, ValueType::Str],
        func: config_kernel,
        single_call: true,
    },
    Builtin {
        name: "add_module",
        args: &[ValueType::Partition, ValueType::Str],
        func: config_add_module,
        single_call: false,
    },
];

pub fn config_name(conf: &mut Config, args: Vec<Value>) -> Result<Value, ConfigError> {
    if args[0].text().trim().is_empty() {
        return Err(ConfigError::new(EmptyName, 0, 0));
    }
    conf.name = Some(String::from(args[0].text()));
    Ok(Value::Empty)
}
pub fn config_partition(conf: &mut Config, args: Vec<Value>) -> Result<Value, ConfigError> {
    if args[0].text().trim().is_empty() {
        return Err(ConfigError::new(EmptyPartition, 0, 0));
    }
    if uefi::Guid::try_parse(args[0].text()).is_err() {
        return Err(ConfigError::new(InvalidPartitionGuid, 0, 0));
    }
    Ok(Value::Partition(PartRef::PartUuid(String::from(
        args[0].text(),
    ))))
}

pub fn config_fs_uuid(conf: &mut Config, args: Vec<Value>) -> Result<Value, ConfigError> {
    if args[0].text().trim().is_empty() {
        return Err(ConfigError::new(EmptyPartition, 0, 0));
    }
    if uefi::Guid::try_parse(args[0].text()).is_err() {
        return Err(ConfigError::new(InvalidPartitionGuid, 0, 0));
    }
    Ok(Value::Partition(PartRef::FsUuid(String::from(
        args[0].text(),
    ))))
}
pub fn config_kernel(conf: &mut Config, args: Vec<Value>) -> Result<Value, ConfigError> {
    if args[1].text().trim().is_empty() {
        return Err(ConfigError::new(EmptyPath, 0, 0));
    }
    let mut fr = FileRef::new();
    fr.partition = args[0].part();
    fr.path = String::from(args[1].text());

    conf.kernel = Some(fr);

    Ok(Value::Empty)
}
pub fn config_add_module(conf: &mut Config, args: Vec<Value>) -> Result<Value, ConfigError> {
    let mut fr = FileRef::new();
    fr.partition = args[0].part();
    fr.path = String::from(args[1].text());

    conf.modules.push(fr);

    Ok(Value::Empty)
}
