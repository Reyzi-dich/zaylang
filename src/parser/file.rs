use crate::ast::File;

use super::Parser;

impl Parser {
  pub fn parse_file(&self) -> File {
    let items = vec![];

    File {
      items
    }
  }
}
