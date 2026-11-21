use crate::lexer::Token;
use crate::ast::{ Item };

use super::Parser;

impl Parser {
  pub fn parse_items(&mut self) -> Vec<Item> {
    let mut items = vec![];

    while self.peek().value != Token::Eof {
      let item = self.parse_item();

      items.push(item);
    }

    items
  }

  pub fn parse_item(&self) -> Item {
    let token = &self.peek().value;

    match token {
      _ => todo!()
    }
  }
}
