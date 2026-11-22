use crate::lexer::Token;
use crate::infra::span::Span;

#[derive(Debug, Clone)]
pub enum ParseErrorKind {
  UnexpectedToken {
    expected: Token,
    got:      Token,
  },

  ExpectedOneOf {
    expected: Vec<Token>,
    got:      Token,
  },

  UnexpectedEof {
    expected: Token,
  },

  ExpectedIdent,

  ExpectedMutability,

  ExpectedExpr {
    got: Token,
  },

  MissingClosingParen,

  MissingClosingBracket,

  ExpectedBlockBody,

  ExpectedColon,

  ExpectedSemicolon,
}

#[derive(Debug, Clone)]
pub struct ParseError {
  pub(super) kind: ParseErrorKind,
  pub(super) hint: Option<String>,
  pub(super) span: Span
}

impl ParseError {
  pub(super) fn new(kind: ParseErrorKind, span: Span) -> Self {
    Self { kind, hint: None, span }
  }

  pub(super) fn with_hint(mut self, hint: impl Into<String>) {
    self.hint = Some(hint.into())
  }
}
