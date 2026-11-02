use crate::infra::diagnostics::{ Diagnostic, DiagnosticCode, ToDiagnostic };

use super::{ LexerError, LexerErrorKind };

impl ToDiagnostic for LexerError {
  fn to_diagnostic(&self) -> Diagnostic {
    let (code, message, primary_message, hint) = match &self.kind {
      LexerErrorKind::UnexpectedCharacter(char) => (
        DiagnosticCode::ZAY01101,
        format!("unexpected character '{}'", char),
        "this character is not valid here",
        None
      ),
      LexerErrorKind::UnterminatedString => (
        DiagnosticCode::ZAY01102,
        "unterminated string literal".into(),
        "string literal opened here",
        Some("Add a closing quotation mark")
      ),
      LexerErrorKind::InvalidEscape(char) => (
        DiagnosticCode::ZAY01106,
        format!("unknown escape sequence '\\{}'", char),
        "invalid escape character",
        Some("Valid escape characters are \\n, \\t, \\r, \\\\, \\\"")
      ),
    };

    let span = self.span;

    let mut diagnostic = Diagnostic::error(code, message);

    diagnostic.add_primary(span, primary_message);

    if let Some(hint_message) = hint {
      diagnostic.add_hint(hint_message);
    }

    diagnostic
  }
}
