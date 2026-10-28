use std::fmt;

use crate::infra::span::Span;

#[derive(Debug, Clone)]
pub struct LexerError {
  pub kind: LexerErrorKind,
  pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LexerErrorKind {
  UnexpectedCharacter(String),
  UnterminatedString,
  InvalidEscape(String)
}

impl Default for LexerErrorKind {
  fn default() -> Self {
    LexerErrorKind::UnexpectedCharacter("".to_string())
  }
}

impl fmt::Display for LexerErrorKind {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      LexerErrorKind::UnexpectedCharacter(char) => 
        write!(f, "unexpected character: '{}'", char),

      LexerErrorKind::UnterminatedString => 
        write!(f, "unterminated string literal"),

      LexerErrorKind::InvalidEscape(char) => 
        write!(f, "invalid escape sequence: '{}'", char),
    }
  }
}
