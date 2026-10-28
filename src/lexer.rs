use std::sync::Arc;
use std::fmt;

use logos::Logos;

use crate::infra::span::{ Spanned, Span };

// -- Token
#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(error = LexerErrorKind)]
pub enum Token {
  // -- Keywords
  #[token("use")] Use,
  #[token("fun")] Fun,

  // -- Symbols
  #[token("(")] LParen,   
  #[token(")")] RParen,
  #[token("{")] LBrace,
  #[token("}")] RBrace,

  #[token(":")] Colon,
  #[token(";")] Semicolon,

  // -- Identifier
  #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*", lex_ident)]
  Identifier(Arc<str>),

  // -- Literals
  // `"..."`
  #[regex(r#""([^"\\\n\r]|\\.)*""#, lex_string)]
  StringLiteral(Arc<str>),

  // `#"..."#`
  #[regex(r##"#"(?:[^"]|"+[^"#])*"*"#"##, lex_multiline_string)]
  MultiLineStringLiteral(Arc<str>),

  // `"...`
  #[regex(r#""([^"\\\n\r]|\\.)*\r?\n"#, |_lex| {
    Err(LexerErrorKind::UnterminatedString)
  })]
  UnterminatedStringNewline(Arc<str>),

  // `"...`
  #[regex(r#""([^"\\\n\r]|\\.)*"#, |_lex| {
    Err(LexerErrorKind::UnterminatedString)
  })]
  UnterminatedStringEof(Arc<str>),

  // `#"...`
  #[regex(r##"#"(?:[^"]|"+[^"#])*"*"##, |_lex| {
    Err(LexerErrorKind::UnterminatedString)
  })]
  UnterminatedMultiLineString(Arc<str>),

  // -- Whitespace
  #[regex(r"[ \n\t\r]+", logos::skip)]
  #[allow(dead_code)]
  Whitespace,

  // -- End of File
  Eof
}

// -- Error
#[derive(Debug, Clone, PartialEq)]
pub enum LexerErrorKind {
  UnexpectedCharacter(String),
  UnterminatedString,
  InvalidEscape(String)
}

// -- Defaults
impl Default for LexerErrorKind {
  fn default() -> Self {
    LexerErrorKind::UnexpectedCharacter("".to_string())
  }
}

// -- Displays
impl fmt::Display for Token {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      // -- Keywords
      Self::Use => write!(f, "use"),
      Self::Fun => write!(f, "fun"),

      // -- Symbols
      Self::LParen => write!(f, "("),
      Self::RParen => write!(f, ")"),
      Self::LBrace => write!(f, "{{"),
      Self::RBrace => write!(f, "}}"),

      Self::Colon     => write!(f, ":"),
      Self::Semicolon => write!(f, ";"),

      // -- Identifier
      Self::Identifier(ident) => write!(f, "{ident}"),

      // -- Literals
      // `"..."`
      Self::StringLiteral(string) => write!(f, "\"{string}\""),

      // `#"..."#`
      Self::MultiLineStringLiteral(string) => write!(f, "#\"{string}\"#"),

      // `"...`
      Self::UnterminatedStringNewline(string) => write!(f, "\"{string}..."),

      // `"...`
      Self::UnterminatedStringEof(string) => write!(f, "\"{string}..."),

      // `#"...`
      Self::UnterminatedMultiLineString(string) => write!(f, "\"{string}..."),

      // -- Whitespace
      Self::Whitespace => write!(f, ""),

      // -- End of File
      Self::Eof => write!(f, "End of file")

    }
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

// -- Helpers
fn lex_string(lexer: &mut logos::Lexer<Token>) -> Result<Arc<str>, LexerErrorKind> {
  let slice = lexer.slice();

  let inner   = &slice[1..slice.len() - 1];
  let decoded = decode_string_escapes(inner)?;

  Ok(Arc::from(decoded.as_str()))
}

fn lex_multiline_string(lexer: &mut logos::Lexer<Token>) -> Result<Arc<str>, LexerErrorKind> {
  let slice = lexer.slice();

  let inner   = &slice[2..slice.len() - 2];
  let decoded = decode_string_escapes(inner)?;

  Ok(Arc::from(decoded.as_str()))
}

fn decode_string_escapes(string: &str) -> Result<String, LexerErrorKind> {
  let mut out   = String::with_capacity(string.len());
  let mut chars = string.chars().peekable();

  while let Some(char) = chars.next() {
    if char != '\\' { out.push(char); continue; }

    match chars.next() {
      Some('\\') => out.push('\\'),
      Some('"')  => out.push('"'),
      Some('n')  => out.push('\n'),
      Some('r')  => out.push('\r'),
      Some('t')  => out.push('\t'),
      Some('0')  => out.push('\0'),
      Some('u')  => {
        if chars.next() != Some('{') {
          return Err(LexerErrorKind::InvalidEscape("u".to_string()));
        }

        let mut hex    = String::new();
        let mut closed = false;

        for char in chars.by_ref() {
          if char == '}' { closed = true; break; }
          hex.push(char);
        }

        if !closed {
          return Err(LexerErrorKind::InvalidEscape(format!("u{{{hex}")));
        }

        let code = u32::from_str_radix(&hex, 16)
          .ok()
          .and_then(char::from_u32)
          .ok_or(LexerErrorKind::InvalidEscape(format!("u{{{hex}}}")))?;

        out.push(code);
      }

      Some(unknown) => return Err(LexerErrorKind::InvalidEscape(unknown.to_string())),

      None => return Err(LexerErrorKind::UnterminatedString),
    }
  }

  Ok(out)
}

fn lex_ident(lex: &mut logos::Lexer<Token>) -> Arc<str> {
  Arc::from(lex.slice())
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

// -- LexerError
#[derive(Debug, Clone)]
pub struct LexerError {
  pub kind: LexerErrorKind,
  pub span: Span,
}

// -- LexerOutput
#[derive(Debug, Clone)]
pub struct LexerOutput {
  pub tokens: Vec<Spanned<Token>>,
  pub errors: Vec<LexerError>,
}

pub fn tokenize(source: &str) -> LexerOutput {
  let mut tokens = Vec::new();
  let mut errors = Vec::new();
  
  let mut lex = Token::lexer(source);

  while let Some(result) = lex.next() {
    let logos_span = lex.span();
    let span = Span::new(logos_span.start, logos_span.end);

    match result {
      Err(LexerErrorKind::UnterminatedString) => {
        let (safe_start, safe_end) = clamp_span_to_opening_quote(source, span.start);

        let span = Span::new(safe_start, safe_end);

        errors.push(LexerError {
          kind: LexerErrorKind::UnterminatedString,
          span
        });
      }

      Err(LexerErrorKind::UnexpectedCharacter(_)) => {
        let end  = floor_char_boundary(source, (span.start + 1).max(span.end));
        let char = source[span.start..end].to_owned();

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
  let eof_span = Span::new(source.len(), source.len());
  tokens.push(Spanned::new(Token::Eof, eof_span));

  LexerOutput { tokens, errors }
}
