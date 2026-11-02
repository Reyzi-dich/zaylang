use codespan_reporting::diagnostic::Diagnostic as CodeSpanDiagnostic;
use codespan_reporting::term::{
  self,
  termcolor::{
    ColorChoice,
    StandardStream
  },
  Config
};

use crate::infra::source_map::{ SourceMap, FilesAdapter };

use super::id::FileId;
use super::diagnostics::{
  Diagnostic,
  DiagnosticSeverity,
  Label,
  ToDiagnostic
};

pub struct Report {
  diagnostics: Vec<Diagnostic>
}

impl Report {
  pub fn new() -> Self {
    let diagnostics = vec![];
    
    Self {
      diagnostics
    }
  }

  pub fn add(&mut self, diagnostic: Diagnostic) {
    self.diagnostics.push(diagnostic);
  }

  pub fn has_errors(&self) -> bool {
    self.diagnostics
      .iter()
      .any(|diagnostic| 
        diagnostic.severity() == DiagnosticSeverity::Error
      )
  }

  fn to_codespan(&self) -> Vec<CodeSpanDiagnostic<FileId>> {
    self.diagnostics
      .iter()
      .map(Into::into)
      .collect()
  }

  pub fn emit(&self, source_map: &SourceMap) {
    let codespan_diagnostics = self.to_codespan();

    let files  = FilesAdapter::new(source_map);
    let writer = StandardStream::stderr(ColorChoice::Auto);
    let config = Config::default();

    for codespan_diagnostic in codespan_diagnostics {
      /*
        * emit, исходя из реализации FileAdapter(см. source_map.rs) -
          единсветнная возможная ошибка тут - это `FileMissing` - 
          что возникает если `HashMap::get` вернул None.
          Если такое случится - это исключительно баг компилятора.
      */
      term::emit_to_io_write(&mut writer.lock(), &config, &files, &codespan_diagnostic)
        .expect("Report Error: failed to retrieve source file for diagnostic emission");

    }
  }
}

pub trait Reportable {
  type Diagnostic: ToDiagnostic;

  fn diagnostics(&self) -> &[Self::Diagnostic];

  fn collect_diagnostics(&self, report: &mut Report) {
    for diagnostic in self.diagnostics() {
      report.diagnostics.push(diagnostic.to_diagnostic());
    }
  }
}

