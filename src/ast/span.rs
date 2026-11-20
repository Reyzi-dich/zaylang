use crate::infra::span::{ Span, GetSpan };

use super::nodes::*;

impl GetSpan for UseImport {
  fn span(&self) -> Span {
    match *self {
      UseImport::All(span)     => span,
      UseImport::Name(_, span) => span
    }
  }
}


