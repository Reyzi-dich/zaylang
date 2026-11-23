use crate::infra::span::{ Span, Spanned };
use crate::ast::{ Identifier, Path, PathSegment };
use crate::lexer::Token;

use super::{ ParseError, ParseErrorKind };

pub struct Parser {
  pub tokens: Vec<Spanned<Token>>,
  pub errors: Vec<ParseError>,
  pub cursor: usize
}

impl Parser {
  pub fn new(tokens: Vec<Spanned<Token>>) -> Self {
    let errors = vec![];
    let cursor = 0;

    Self {
      tokens,
      errors,
      cursor
    }
  }

  pub fn peek(&self) -> &Spanned<Token> {
    &self.tokens[self.cursor]
  } 

  pub fn peek_ahead(&self, offset: usize) -> &Spanned<Token> {
    &self.tokens[self.cursor + offset]
  }

  pub fn previous(&self) -> &Spanned<Token> {
    let offset = 1;

    &self.tokens[self.cursor - offset]
  }

  pub fn check(&self, expected_token: &Token) -> bool {
    &self.tokens[self.cursor].value == expected_token
  }

  pub fn eat(&mut self) -> &Spanned<Token> {
    let current_token = &self.tokens[self.cursor];
    self.cursor += 1;

    current_token
  }

  pub fn eat_if(&mut self, expected_token: &Token) -> bool {
    if self.check(expected_token) {
      self.cursor += 1;
      true
    } else {
      false
    }
  }

  pub fn eat_expect(&mut self, expected_token: &Token) -> Result<(), ()> {
    let current_token = &self.tokens[self.cursor];

    if &current_token.value == expected_token {
      // -- * Используем ручной так как borrow checker жалуется.
      self.cursor += 1;

      Ok(())
    } else {
      match expected_token {
        Token::Colon => {
          let kind = ParseErrorKind::ExpectedColon;
          let span = self.previous().span;

          let error = ParseError::new(
            kind,
            span
          );

          self.errors.push(error);

          Err(())
        }

        Token::Semicolon => {
          let kind = ParseErrorKind::ExpectedSemicolon;
          let span = self.previous().span;

          let error = ParseError::new(
            kind,
            span
          );

          self.errors.push(error);

          Ok(())
        }

        _ => {
          let expected = expected_token.clone();
          let got      = current_token.value.clone();

          let kind = ParseErrorKind::UnexpectedToken {
            expected,
            got
          };
            
          let span = current_token.span;

          let error = ParseError::new(
            kind,
            span
          );

          self.errors.push(error);

          Err(())
        }
      }
    }
  }

  pub fn eat_expect_any(&mut self, expected_tokens: &[Token]) -> Result<&Token, ()> {
    let current_token = &self.tokens[self.cursor].value;
    let is_matched = expected_tokens.contains(current_token);

    if is_matched {
      // -- * Используем ручной так как borrow checker жалуется.
      self.cursor += 1;

      Ok(current_token)
    } else {
      let expected = expected_tokens.to_vec();
      let got      = current_token.clone();

      let kind = ParseErrorKind::ExpectedOneOf { 
        expected,
        got
      };

      let span = self.current_span();

      let error = ParseError::new(
        kind,
        span
      );

      self.errors.push(error);

      Err(())
    }
  }

  pub fn expect_identifier(&mut self) -> Result<Identifier, ()> {
    match self.peek().value.clone() {
      Token::Identifier(name) => {
        let span = self.eat().span.clone();

        let identifier = Identifier { 
          name, 
          span 
        };

        Ok(identifier)
      }

      _ => {
        let span = self.current_span();

        let kind = ParseErrorKind::ExpectedIdent;

        let error = ParseError::new(
          kind,
          span
        );

        self.errors.push(error);

        Err(())
      }
    }
  }

  pub fn parse_path(&mut self) -> Result<Path, ()> {
    let start = self.current_span();

    let first_segment = self.parse_path_segment()?;

    let mut segments = vec![first_segment];

    while self.peek().value == Token::Colon {
      self.eat();

      let segment = self.parse_path_segment()?;

      segments.push(segment);
    }

    // исключаем текущий токен, на котом сейчас стоит курсор.
    let end = self.previous_span();

    let span = start.merge(end);

    let path = Path {
      segments,
      span
    };

    Ok(path)
  }

  fn parse_path_segment(&mut self) -> Result<PathSegment, ()> {
    let span = self.current_span();

    let name = self.expect_identifier()?;

    let path_segment = PathSegment {
      name,
      span
    };

    Ok(path_segment)
  }

  pub fn current_span(&self) -> Span {
    self.peek().span.clone()
  }

  pub fn previous_span(&self) -> Span {
    self.previous().span.clone()
  }

  pub fn push_error(&mut self, error: ParseError) {
    self.errors.push(error);
  }
}
