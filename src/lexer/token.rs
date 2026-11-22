use std::sync::Arc;
use std::fmt;

use logos::Logos;

use super::LexerErrorKind;

#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(error = LexerErrorKind)]
pub enum Token {
  // -- Keywords
  #[token("use")] Use,
  #[token("mod")] Mod,
  #[token("pkg")] Pkg,
  #[token("all")] All,
  #[token("fun")] Fun,

  // -- Symbols
  #[token("(")] LParen,   
  #[token(")")] RParen,
  #[token("{")] LBrace,
  #[token("}")] RBrace,

  #[token(",")] Comma,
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

impl fmt::Display for Token {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      // -- Keywords
      Self::Use => write!(f, "use"),
      Self::Mod => write!(f, "mod"),
      Self::Pkg => write!(f, "pkg"),
      Self::All => write!(f, "all"),
      Self::Fun => write!(f, "fun"),

      // -- Symbols
      Self::LParen => write!(f, "("),
      Self::RParen => write!(f, ")"),
      Self::LBrace => write!(f, "{{"),
      Self::RBrace => write!(f, "}}"),

      Self::Comma     => write!(f, ","),
      Self::Colon     => write!(f, ":"),
      Self::Semicolon => write!(f, ";"),

      // -- Identifier
      Self::Identifier(ident) => write!(f, "{ident}"),

      // -- Literals
      // `"..."`
      Self::StringLiteral(string) => write!(f, "\"{}\"", string.escape_debug().to_string()),

      // `#"..."#`
      Self::MultiLineStringLiteral(string) => write!(f, "#\"{}\"#", string.escape_debug().to_string()),

      // `"...`
      Self::UnterminatedStringNewline(string) => write!(f, "\"{}...", string.escape_debug().to_string()),

      // `"...`
      Self::UnterminatedStringEof(string) => write!(f, "\"{}...", string.escape_debug().to_string()),

      // `#"...`
      Self::UnterminatedMultiLineString(string) => write!(f, "\"{}...", string.escape_debug().to_string()),

      // -- Whitespace
      Self::Whitespace => write!(f, ""),

      // -- End of File
      Self::Eof => write!(f, "End of file")

    }
  }
}

impl Token {
  pub fn kind_name(&self) -> &'static str {
    match self {
      Token::Use | 
      Token::Mod |
      Token::Pkg |
      Token::All |
      Token::Fun
        => "keyword",

      Token::LParen | Token::RParen | 
      Token::LBrace | Token::RBrace | 
      Token::Semicolon | 
      Token::Colon     |
      Token::Comma  
        => "symbol",

      Token::Identifier(_) 
        => "ident",

      Token::StringLiteral(_) | Token::MultiLineStringLiteral(_)
        => "literal",

      Token::Eof
        => "eof",

      Token::UnterminatedStringEof(_)       | 
      Token::UnterminatedStringNewline(_)   |
      Token::UnterminatedMultiLineString(_) 
        => "unterminated string",

      Token::Whitespace 
        => "whitespace"
    }
  }
}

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
