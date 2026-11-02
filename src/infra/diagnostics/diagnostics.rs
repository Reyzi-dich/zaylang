use codespan_reporting::diagnostic::{
  Diagnostic as CodeSpanDiagnostic, 
  Label      as CodeSpanLabel, 
  Severity   as CodeSpanSeverity
};

use crate::infra::span::Span;
use crate::infra::id::FileId;

use super::codes::DiagnosticCode;

// -- Severity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticSeverity {
  Error,
  Warning
}

// -- LabelStyle
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LabelStyle {
  Primary,
  Secondary
}

// -- Label
#[derive(Debug, Clone)]
pub struct Label {
  span:    Span,
  message: String,
  style:   LabelStyle 
}

impl Label {
  fn new(
    span:    Span,
    message: impl Into<String>,
    style:   LabelStyle 
  ) -> Self {
    let message = message.into();

    Self {
      span,
      message,
      style
    }
  }
}

// -- Diagnostic
#[derive(Debug, Clone)]
pub struct Diagnostic {
  severity: DiagnosticSeverity,
  message:  String,
  labels:   Vec<Label>,
  hints:    Vec<String>,
  notes:    Vec<String>,
  code:     DiagnosticCode
}

impl Diagnostic {
  pub fn error(code: DiagnosticCode, message: impl Into<String>) -> Self {
    let message = message.into();

    let severity = DiagnosticSeverity::Error;
    let labels   = vec![];
    let hints    = vec![];
    let notes    = vec![];
    
    Self {
      severity,
      message,
      labels,
      hints,
      notes,
      code
    }
  }

  pub fn warning(code: DiagnosticCode, message: impl Into<String>) -> Self {
    let message = message.into();

    let severity = DiagnosticSeverity::Warning;
    let labels   = vec![];
    let hints    = vec![];
    let notes    = vec![];
    
    Self {
      severity,
      message,
      labels,
      hints,
      notes,
      code
    }
  }

  pub fn add_primary(&mut self, span: Span, message: impl Into<String>) {
    let label = Label::new(span, message, LabelStyle::Primary);

    self.labels.push(label);
  }

  pub fn add_secondary(&mut self, span: Span, message: impl Into<String>) {
    let label = Label::new(span, message, LabelStyle::Secondary);

    self.labels.push(label);
  }

  pub fn add_hint(&mut self, message: impl Into<String>) {
    self.hints.push(message.into());
  }

  pub fn add_note(&mut self, message: impl Into<String>) {
    self.notes.push(message.into());
  }

  pub fn severity(&self) -> DiagnosticSeverity {
    self.severity
  }

  pub fn message(&self) -> &str {
    &self.message
  }

  pub fn labels(&self) -> &[Label] {
    &self.labels
  }

  pub fn hints(&self) -> &[String] {
    &self.hints
  }

  pub fn notes(&self) -> &[String] {
    &self.notes
  }

  pub fn code(&self) -> &DiagnosticCode {
    &self.code
  }
}

impl From<&Diagnostic> for CodeSpanDiagnostic<FileId> {
  fn from(diagnostic: &Diagnostic) -> Self {
    let severity = match diagnostic.severity() {
      DiagnosticSeverity::Error   => CodeSpanSeverity::Error,
      DiagnosticSeverity::Warning => CodeSpanSeverity::Warning,
    };

    let labels = diagnostic.labels()
      .iter()
      .map(|label| {
        let key   = label.span.file_id;
        let range = label.span.start..label.span.end;

        let codespan_label = match label.style {
          LabelStyle::Primary   => CodeSpanLabel::primary(key, range),
          LabelStyle::Secondary => CodeSpanLabel::secondary(key, range),
        };

        codespan_label.with_message(label.message.clone())
      })
      .collect();

    let mut notes = vec![];
    for note in diagnostic.notes() {
      notes.push(format!("note: {note}"));
    }
    for hint in diagnostic.hints() {
      notes.push(format!("hint: {hint}"));
    }

    let message = diagnostic.message().to_owned();

    let code = diagnostic.code();

    let codespan_diagnostic = CodeSpanDiagnostic::new(severity)
      .with_message(message)
      .with_labels(labels)
      .with_notes(notes)
      .with_code(code);

    codespan_diagnostic
  }
}

/*
  ? Почему для этого отдельный создан трейт 
    вместо ручного From<...> for Diagnostic?
  ! Чтобы было явно понятно во что тип переводится, 
    метод `into()` не может дать такой конкретики 
    без укзаания типа в дженерик параметре - что весьма громоздко.
*/
pub trait ToDiagnostic {
  fn to_diagnostic(&self) -> Diagnostic;
}
