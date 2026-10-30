use logos::Logos;

use crate::infra::span::{
  Span,
  Spanned,
  PkgId,
  ModId
};

use super::Token;
use super::{ LexerError, LexerErrorKind };

#[derive(Debug, Clone)]
pub struct LexerOutput {
  pub tokens: Vec<Spanned<Token>>,
  pub errors: Vec<LexerError>,
}

pub fn tokenize(pkg_id: PkgId, mod_id: ModId, input: &str) -> LexerOutput {
  let mut tokens = Vec::new();
  let mut errors = Vec::new();
  
  let mut lexer = Token::lexer(input);

  while let Some(result) = lexer.next() {
    let logos_span = lexer.span();
    let span = Span::new(pkg_id, mod_id, logos_span.start, logos_span.end);

    match result {
      Err(LexerErrorKind::UnterminatedString) => {
        let (safe_start, safe_end) = clamp_span_to_opening_quote(input, span.start);

        let span = Span::new(pkg_id, mod_id, safe_start, safe_end);

        errors.push(LexerError {
          kind: LexerErrorKind::UnterminatedString,
          span
        });
      }

      Err(LexerErrorKind::UnexpectedCharacter(_)) => {
        let end  = floor_char_boundary(input, (span.start + 1).max(span.end));
        let char = input[span.start..end].to_owned();

        errors.push(LexerError {
          kind: LexerErrorKind::UnexpectedCharacter(char),
          span
        });
      }

      Err(LexerErrorKind::InvalidEscape(char)) => {
        errors.push(LexerError {
          kind: LexerErrorKind::InvalidEscape(char),
          span
        })
      }

      // Остальные нормальные токены
      Ok(other) => tokens.push(Spanned::new(other, span)),
    }
  }

  // Добавляем Eof вручную, так будет удобнее парсеру
  let eof_span = Span::new(pkg_id, mod_id, input.len(), input.len());
  tokens.push(Spanned::new(Token::Eof, eof_span));

  LexerOutput { tokens, errors }
}

fn clamp_span_to_opening_quote(source: &str, start: usize) -> (usize, usize) {
  let safe_start = floor_char_boundary(source, start);
  
  // ищем конец строки где открылась кавычка
  let line_end = source[safe_start..]
    .char_indices()
    .find(|(_, ch)| *ch == '\n')
    .map(|(offset, _)| safe_start + offset)
    .unwrap_or(source.len());
  
  // end минимум на 1 больше start
  let safe_end = line_end.max(safe_start + 1).min(source.len());
  
  (safe_start, safe_end)
}

// Отматываем назад до ближайшей валидной границы char
fn floor_char_boundary(string: &str, mut i: usize) -> usize {
  if i >= string.len() {
    return string.len();
  }
  // UTF-8 continuation bytes имеют вид 10xxxxxx (0x80..=0xBF)
  while i > 0 && (string.as_bytes()[i] & 0xC0) == 0x80 {
    i -= 1;
  }
  i
}

