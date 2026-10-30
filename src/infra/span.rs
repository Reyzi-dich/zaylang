use std::fmt;

pub type PkgId  = u32;
pub type ModId  = u32;

// -- Span
#[derive(Copy, PartialEq, Eq, Debug, Clone)]
pub struct Span {
  pub pkg_id: PkgId,
  pub mod_id: ModId,
  pub start:  usize,
  pub end:    usize,
}

impl Span {
  pub fn new(
    pkg_id: PkgId,
    mod_id: ModId,
    start:  usize,
    end:    usize
  ) -> Self {
    Self {
      pkg_id,
      mod_id,
      start,
      end
    }
  }

  pub fn dummy() -> Self {
    Self {
      pkg_id: 0,
      mod_id: 0,
      start:  0,
      end:    0
    }
  }

  pub fn merge(self, other: Self) -> Self {
    assert_eq!(self.pkg_id, other.pkg_id, "Error: merge: spans from different packages");
    assert_eq!(self.mod_id, other.mod_id, "Error: merge: spans from different modules");

    let pkg_id = self.pkg_id;
    let mod_id = self.mod_id;
    let start  = self.start.min(other.start);
    let end    = self.end.max(other.end);

    Self::new(
      pkg_id,
      mod_id,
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
    write!(f, "{}:{}:{}:{}", self.pkg_id, self.mod_id, self.start, self.end)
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
