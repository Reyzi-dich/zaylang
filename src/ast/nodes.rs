use std::sync::Arc;

use crate::infra::span::Span;

// -- File
#[derive(Debug)]
pub struct File {
  pub items: Vec<Item>
}

// -- Basics
#[derive(Debug, Clone)]
pub struct Identifier {
  pub name: Arc<str>,
  pub span: Span
}

#[derive(Debug, Clone)]
pub struct PathSegment {
  pub name:     Identifier,
  pub span:     Span,
}

#[derive(Debug, Clone)]
pub struct Path {
  pub segments: Vec<PathSegment>,
  pub span:     Span,
}

#[derive(Debug)]
pub struct Block {
  pub stmts: Vec<Stmt>,
  pub span:  Span
}

// -- Items
#[derive(Debug)]
pub enum Item {
  Use(UseItem),
  Fun(FunItem)
}

#[derive(Debug)]
pub struct UseItem {
  pub imported: Vec<UseImport>,
  pub path:     Path,
  pub span:     Span
}

#[derive(Debug)]
pub enum UseImport {
  All(Span),
  Name(Path, Span)
}

#[derive(Debug)]
pub struct FunHeader {
  pub name: Identifier,
  pub span: Span
}

#[derive(Debug)]
pub struct FunItem {
  pub header: FunHeader,
  pub body:   Block,
  pub span:   Span
}

// -- Statements
#[derive(Debug)]
pub enum Stmt {
  Expr(Expr)
}

// -- Expressions
#[derive(Debug)]
pub enum Expr {
  Path(Path),
  Call(CallExpr)
}

#[derive(Debug)]
pub struct CallExpr {
  pub callee: Box<Expr>,
  pub args:   Vec<CallArg>,
  pub span:   Span
}

#[derive(Debug)]
pub struct CallArg {
  pub value: Expr,
  pub span:  Span
}
