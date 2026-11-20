use std::fmt;

use super::id::{ PkgId, ModId, FileId };

// -- Span
#[derive(Copy, PartialEq, Eq, Debug, Clone)]
pub struct Span {
  pub file_id: FileId,
  pub start:   usize,
  pub end:     usize,
}

impl Span {
  pub fn new(
    file_id: FileId,
    start:   usize,
    end:     usize
  ) -> Self {
    Self {
      file_id,
      start,
      end
    }
  }

  pub fn merge(self, other: Self) -> Self {
    assert_eq!(self.file_id.pkg_id(), other.file_id.pkg_id(), "Error: merge: the spans from different packages");
    assert_eq!(self.file_id.mod_id(), other.file_id.mod_id(), "Error: merge: the spans from different modules");

    let file_id = self.file_id;
    let start   = self.start.min(other.start);
    let end     = self.end.max(other.end);

    Self::new(
      file_id,
      start,
      end
    )
  }

  pub fn len(self) -> usize {
    self.end - self.start
  }

  pub fn is_empty(self) -> bool {
    self.start == self.end
  }
}

impl fmt::Display for Span {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}:{}:{}:{}", 
      self.file_id.pkg_id(),
      self.file_id.mod_id(),
      self.start,
      self.end
    )
  }
}

// -- Spanned
#[derive(Copy, PartialEq, Eq, Debug, Clone)]
pub struct Spanned<T> {
  pub value: T,
  pub span:  Span
}

impl<T> Spanned<T> {
  pub fn new(value: T, span: Span) -> Self {
    Self { value, span }
  }
}

// -- Spanning
pub trait GetSpan {
  fn span(&self) -> Span;
}
