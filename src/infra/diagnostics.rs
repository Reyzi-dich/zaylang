use super::span::Span;

// -- Severity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticSeverity {
  Error,
  Warning
}

// -- LabelStyle
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelStyle {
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
  pub fn new(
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
}

impl Diagnostic {
  pub fn error(message: impl Into<String>) -> Self {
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
    }
  }

  pub fn warning(message: impl Into<String>) -> Self {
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
}


