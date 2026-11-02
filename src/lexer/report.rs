use crate::infra::report::Reportable;
use super::{ LexerOutput, LexerError };

impl Reportable for LexerOutput {
  type Diagnostic = LexerError;

  fn diagnostics(&self) -> &[Self::Diagnostic] {
    &self.errors
  }
}
