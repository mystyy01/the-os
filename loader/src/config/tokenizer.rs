use core::fmt::Display;

use alloc::{fmt, string::String, vec::Vec};

use crate::{
    config::{
        ConfigError,
        ConfigErrorKind::{self, UnexpectedChar},
        tokenizer::Token::Name,
    },
    error::LoaderError,
};

pub enum Token {
    LParen,
    RParen,
    Comma,
    Name(String), // name is better than ident
    Str(String),
}

impl Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::Comma => write!(f, ","),
            Token::Name(name) => write!(f, "name: {}", name),
            Token::Str(stringlit) => write!(f, "str: {}", stringlit),
        }
    }
}

pub struct Tokenizer {
    src: String,

    pos: usize,
    line: usize,
    col: usize,

    tokens: Vec<Token>,
}

impl Tokenizer {
    pub fn new() -> Self {
        Tokenizer {
            src: String::new(),
            pos: 0,
            line: 1,
            col: 1,
            tokens: Vec::new(),
        }
    }
    fn current_char(&self) -> Option<char> {
        self.src.chars().nth(self.pos)
    }
    fn look_ahead(&self, offset: usize) -> Option<char> {
        self.src.chars().nth(self.pos + offset)
    }

    fn advance(&mut self) -> Result<(), ConfigError> {
        if self.current_char() == Some('\n') {
            self.line += 1;
            self.col = 0;
        }
        self.pos += 1;
        self.col += 1;
        Ok(())
    }

    fn skip_whitespace(&mut self) -> Result<(), ConfigError> {
        while self.current_char().is_some_and(|c| c.is_whitespace()) {
            self.advance()?
        }
        Ok(())
    }
    fn skip_comments(&mut self) -> Result<(), ConfigError> {
        if self.current_char() == Some('/') && self.look_ahead(1) == Some('/') {
            while self.current_char().is_some_and(|c| c != '\n') {
                self.advance()?
            }
        }
        Ok(())
    }

    fn push_token(&mut self, t: Token) -> Result<(), ConfigError> {
        self.tokens.push(t);
        Ok(())
    }

    pub fn tokenize(mut self, src: String) -> Result<Vec<Token>, ConfigError> {
        self.src = src;
        loop {
            self.skip_whitespace()?;
            // comments can follow each other, so go round again after one
            if self.current_char() == Some('/') && self.look_ahead(1) == Some('/') {
                self.skip_comments()?;
                continue;
            }

            let Some(c) = self.current_char() else { break };

            if c.is_alphabetic() || c == '_' {
                // name
                let mut name: String = String::new();
                while let Some(ch) = self.current_char() {
                    if !(ch.is_alphanumeric() || ch == '_') {
                        break;
                    }
                    name.push(ch);
                    self.advance()?;
                }
                self.push_token(Token::Name(name))?;
            } else if c == '"' {
                // string, error points at the opening quote
                let (start_line, start_col) = (self.line, self.col);
                self.advance()?;
                let mut quote_open = true;
                let mut str = String::new();
                while let Some(ch) = self.current_char() {
                    self.advance()?;
                    if ch == '"' {
                        quote_open = false;
                        break;
                    }
                    str.push(ch);
                }
                if quote_open {
                    return Err(ConfigError::new(
                        ConfigErrorKind::UnterminatedString,
                        start_line,
                        start_col,
                    ));
                }

                self.push_token(Token::Str(str))?;
            } else if c == '(' {
                self.push_token(Token::LParen)?;
                self.advance()?;
            } else if c == ')' {
                self.push_token(Token::RParen)?;
                self.advance()?;
            } else if c == ',' {
                self.push_token(Token::Comma)?;
                self.advance()?;
            } else {
                return Err(ConfigError::new(UnexpectedChar(c), self.line, self.col));
            }
        }

        Ok(self.tokens)
    }
}
