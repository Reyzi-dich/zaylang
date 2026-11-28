use crate::lexer::Token;
use crate::ast::{ Block, FunHeader, FunItem, Item, UseImport, UseItem };

use super::Parser;

impl Parser {
  pub fn parse_items(&mut self) -> Result<Vec<Item>, ()> {
    let mut items = vec![];

    while self.peek().value != Token::Eof {
      let item = self.parse_item()?;

      items.push(item);
    }

    Ok(items)
  }

  pub fn parse_item(&mut self) -> Result<Item, ()> {
    let token = &self.peek().value;

    let result = match token {
      Token::Use => {
        let use_item = self.parse_use_item()?;

        Item::Use(use_item)
      },
      Token::Fun => {
        let fun_item = self.parse_fun_item()?;

        Item::Fun(fun_item)
      }
      _ => todo!()
    };

    Ok(result)
  }

  pub fn parse_fun_header(&mut self) -> Result<FunHeader, ()> {
    let start = self.current_span();

    self.eat_expect(&Token::Fun)?;

    let name = self.expect_identifier()?;

    if self.eat_if(&Token::LParen) {

      self.eat_expect(&Token::RParen)?;
    }

    let end = self.previous_span();

    let span = start.merge(end);

    let fun_header = FunHeader {
      name,
      span
    };

    Ok(fun_header)
  }

  pub fn parse_fun_item(&mut self) -> Result<FunItem, ()> {
    let start = self.current_span();

    let header = self.parse_fun_header()?;

    let body = {
      let start = self.current_span();

      self.eat_expect(&Token::LBrace)?;
      self.eat_expect(&Token::RBrace)?;

      let end = self.previous_span();

      let span = start.merge(end);

      let stmts = vec![];

      Block {
        stmts,
        span
      }
    };

    let end = body.span;

    let span = start.merge(end);

    let fun_item = FunItem {
      header,
      body,
      span
    };

    Ok(fun_item)
  }

  pub fn parse_use_item(&mut self) -> Result<UseItem, ()> {
    let start = self.current_span();

    self.eat_expect(&Token::Use)?;

    let _ = self.eat_expect_any(&[Token::Pkg, Token::Mod])?;

    let path = self.parse_path()?;

    let mut imported = vec![];

    if self.eat_if(&Token::LBrace) {
      let first_use_import = self.parse_use_import()?;

      imported.push(first_use_import);

      while self.peek().value == Token::Comma {
        self.eat();

        let use_import = self.parse_use_import()?;

        imported.push(use_import); 
      }

      self.eat_expect(&Token::RBrace)?;
    }

    self.eat_expect(&Token::Semicolon)?;

    let end  = self.previous_span();

    let span = start.merge(end);

    let use_item = UseItem {
      imported,
      path,
      span
    };

    Ok(use_item)
  }

  pub fn parse_use_import(&mut self) -> Result<UseImport, ()> {
    let start = self.current_span();

    if self.eat_if(&Token::All) {
      let span = start;

      let use_import = UseImport::All(span);

      return Ok(use_import)
    }

    let path = self.parse_path()?;

    let end = path.span;

    let span = start.merge(end);

    let use_import = UseImport::Name(path, span);

    Ok(use_import)
  }
}
