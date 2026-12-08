use crate::config::{ConfigErrorKind::Eof, tokenizer::Spanned};
use alloc::{string::String, vec::Vec};

use crate::config::{
    ConfigError,
    ConfigErrorKind::UnexpectedToken,
    tokenizer::Token::{self, LParen, RParen},
};

#[derive(Clone, Debug)]
pub struct Call {
    pub name: String,
    pub args: Vec<Expr>,
    pub line: usize,
    pub col: usize,
}

#[derive(Clone, Debug)]
pub enum Expr {
    Str(String),
    Call(Call),
}

#[derive(Clone, Debug)]
pub struct Program {
    pub calls: Vec<Call>,
}

pub struct Parser {
    pub tokens: Vec<Spanned>,

    pub pos: usize,

    pub tree: Program,
}

impl Parser {
    pub fn new() -> Self {
        Parser {
            tokens: Vec::new(),
            pos: 0,
            tree: Program { calls: Vec::new() },
        }
    }

    fn current_token(&self) -> Option<&Token> {
        self.tokens.get(self.pos).map(|s| &s.tok)
    }
    fn look_ahead(&self, offset: usize) -> Option<&Token> {
        self.tokens.get(self.pos + offset).map(|s| &s.tok)
    }
    fn advance(&mut self, n: usize) -> Result<(), ConfigError> {
        self.pos += n; // TODO: increment line/col
        Ok(())
    }

    fn here(&self) -> (usize, usize) {
        if let Some(s) = self.tokens.get(self.pos) {
            return (s.line, s.col);
        }

        if let Some(s) = self.tokens.last() {
            return (s.line, s.col);
        }
        (1, 1)
    }

    fn consume(&mut self) -> Result<Token, ConfigError> {
        let Some(t) = self.current_token().cloned() else {
            let (line, col) = self.here();
            return Err(ConfigError::new(Eof, line, col));
        };
        self.advance(1)?;
        Ok(t)
    }

    fn expect(&mut self, t: Token) -> Result<(), ConfigError> {
        if self.current_token() != Some(&t) {
            let (line, col) = self.here();
            Err(ConfigError::new(UnexpectedToken, line, col))
        // properly
        } else {
            self.advance(1)?;
            Ok(())
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, ConfigError> {
        let (line, col) = self.here();
        let token = self.consume()?;

        match token {
            Token::Name(name) => {
                // name
                self.expect(LParen)?;

                let mut args: Vec<Expr> = Vec::new();
                if !matches!(self.current_token(), Some(Token::RParen)) {
                    loop {
                        args.push(self.parse_primary()?);
                        if !matches!(self.current_token(), Some(Token::Comma)) {
                            break;
                        }
                        self.consume()?;
                        continue;
                    }
                }
                self.expect(RParen)?;
                Ok(Expr::Call(Call {
                    name,
                    args,
                    line,
                    col,
                }))
            }
            Token::Str(s) => {
                // stringlit s
                Ok(Expr::Str(s))
            }
            _ => {
                let (line, col) = self.here();
                Err(ConfigError::new(UnexpectedToken, line, col))
            }
        }
    }

    pub fn parse(&mut self, tokens: Vec<Spanned>) -> Result<Program, ConfigError> {
        self.tokens = tokens;

        while self.current_token().is_some() {
            let expr = self.parse_primary()?;
            match expr {
                Expr::Call(c) => {
                    self.tree.calls.push(c);
                }
                Expr::Str(_) => {
                    return {
                        let (line, col) = self.here();
                        Err(ConfigError::new(UnexpectedToken, line, col))
                    };
                }
            }
        }

        Ok(self.tree.clone())
    }
}
