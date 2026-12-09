use crate::config::Config;
use crate::config::ConfigError;
use crate::config::ConfigErrorKind::DuplicateCall;
use crate::config::ConfigErrorKind::{NoKernel, UnknownFunction, WrongArgCount, WrongArgType};
use crate::config::config_functions::BUILTINS;
use crate::config::parser::Expr;
use crate::config::parser::Expr::{Call, Str};
use crate::config::parser::Program;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ValueType {
    Str,
    Partition,
    Empty,
}

pub enum Value {
    Str(String),
    Partition(PartRef),
    Empty,
}

impl Value {
    pub fn ty(&self) -> ValueType {
        match self {
            Value::Str(_) => ValueType::Str,
            Value::Partition(_) => ValueType::Partition,
            Value::Empty => ValueType::Empty,
        }
    }
    pub fn text(&self) -> &str {
        match self {
            Value::Str(s) => s,
            Value::Partition(_) => "",
            Value::Empty => "",
        }
    }
    pub fn part(&self) -> PartRef {
        match self {
            Value::Partition(p) => p.clone(),
            _ => unreachable!(),
        }
    }
}

#[derive(Clone, Debug)]
pub enum PartRef {
    PartUuid(String),
    FsUuid(String),
}
#[derive(Debug)]
pub struct FileRef {
    pub partition: PartRef,
    pub path: String,
}

impl FileRef {
    pub fn new() -> Self {
        FileRef {
            partition: PartRef::PartUuid(String::new()),
            path: String::new(),
        }
    }
}

pub struct Executor {
    called: Vec<&'static str>,
}

impl Executor {
    pub fn new() -> Self {
        Executor { called: Vec::new() }
    }
    fn eval(&mut self, conf: &mut Config, expr: Expr) -> Result<Value, ConfigError> {
        match expr {
            Str(s) => Ok(Value::Str(s)),
            Call(c) => {
                let mut args: Vec<Value> = Vec::new();
                for arg in c.args {
                    args.push(self.eval(conf, arg)?);
                }
                for b in BUILTINS {
                    if b.name != c.name {
                        continue;
                    }
                    if b.single_call && self.called.contains(&b.name) {
                        return Err(ConfigError::new(
                            DuplicateCall(String::from(b.name)),
                            c.line,
                            c.col,
                        ));
                    }
                    if args.len() != b.args.len() {
                        return Err(ConfigError::new(WrongArgCount, c.line, c.col));
                    }
                    for i in 0..args.len() {
                        if args[i].ty() != b.args[i] {
                            return Err(ConfigError::new(WrongArgType, c.line, c.col));
                        }
                    }

                    self.called.push(b.name);
                    return match (b.func)(conf, args) {
                        Ok(v) => Ok(v),
                        Err(mut e) => {
                            e.line = c.line;
                            e.col = c.col;
                            Err(e)
                        }
                    };
                }
                Err(ConfigError::new(UnknownFunction(c.name), c.line, c.col))
            }
        }
    }

    pub fn execute(&mut self, ast: Program) -> Result<Config, ConfigError> {
        let mut conf = Config::default();

        for call in ast.calls {
            self.eval(&mut conf, Call(call))?;
        }

        if !conf.kernel.is_some() {
            return Err(ConfigError::new(NoKernel, 0, 0));
        }

        Ok(conf)
    }
}
