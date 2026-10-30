use std::fmt;

// -- Span
#[derive(Copy, PartialEq, Eq, Debug, Clone)]
pub struct Span {
  pub start: usize,
  pub end:   usize,
}

impl Span {
  pub fn new(start: usize, end: usize) -> Self {
    Self {
      start,
      end
    }
  }

  pub fn dummy() -> Self {
    Self {
      start: 0,
      end:   0,
    }
  }

  pub fn merge(self, other: Self) -> Self {
    let start = self.start;
    let end   = other.end;

    Self {
      start,
      end
    }
  }

  pub fn len(self) -> usize {
    self.end - self.start
  }

  pub fn is_empty(self) -> bool {
    self.start == self.end
  }
}

impl fmt::Display for Span {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "{}:{}", self.start, self.end)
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
