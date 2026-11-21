use crate::ast::File;

use super::Parser;

impl Parser {
  pub fn parse_file(&mut self) -> File {
    let items = self.parse_items();

    File {
      items
    }
  }
}
