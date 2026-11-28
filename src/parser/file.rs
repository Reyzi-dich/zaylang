use crate::ast::File;

use super::Parser;

impl Parser {
  pub fn parse_file(&mut self) -> Result<File, ()> {
    let items = self.parse_items()?;

    let file = File {
      items
    };

    Ok(file)
  }
}
