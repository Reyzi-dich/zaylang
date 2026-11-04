use std::fmt;
use std::io;

use owo_colors::OwoColorize;

use crate::infra::span::Spanned;

use super::{ Token, LexerOutput };

impl fmt::Display for Spanned<Token> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let token_kind  = &self.value.kind_name();
    let token_value = &self.value.to_string();
    let span        = &self.span.to_string();

    write!(f, " {:>10}  {:<7}  {}",
      &self.span.to_string().dimmed(),
      &self.value.kind_name().cyan(),
      &self.value.to_string().yellow()
    )
  }
}

impl LexerOutput {
  pub fn dump_tokens<W: io::Write>(&self, mut writer: W) -> io::Result<()> {
    for token in &self.tokens {
      writeln!(writer, "{token}")?
    }

    Ok(())
  }
}
