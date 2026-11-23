use std::fmt;

use crate::infra::pretty_tree::{ PrettyTree, PrettyBranch };
use crate::infra::span::{ GetSpan, Span };

use super::nodes::*;

impl From<&File> for PrettyTree {
  fn from(file: &File) -> Self {
    let mut pretty_tree = PrettyTree::new();

    for item in &file.items {
      let branch = item.into();

      pretty_tree.add_branch(branch);
    }

    pretty_tree
  }
}

impl From<&Item> for PrettyBranch {
  fn from(item: &Item) -> Self {
    match item {
      Item::Fun(fun_item) => fun_item.into(),
      Item::Use(use_item) => use_item.into()
    }
  }
}

impl From<&FunHeader> for PrettyBranch {
  fn from(fun_header: &FunHeader) -> Self {
    let name = (&fun_header.name).into();

    let children = vec![name];

    let label = with_span("FunHeader", fun_header.span);

    PrettyBranch::branch(label, children)
  }
}

impl From<&FunItem> for PrettyBranch {
  fn from(fun_item: &FunItem) -> Self {
    let header = (&fun_item.header).into();
    let body   = (&fun_item.body).into();

    let children = vec![header, body];

    let label = with_span("FunItem", fun_item.span);

    PrettyBranch::branch(label, children)
  }
}

impl From<&Block> for PrettyBranch {
  fn from(block: &Block) -> Self {
    let mut children = vec![];

    for stmt in &block.stmts {
      let stmt = stmt.into();

      children.push(stmt);
    }

    let label = with_span("Block", block.span);

    PrettyBranch::branch(label, children)

  }
}

impl From<&Stmt> for PrettyBranch {
  fn from(stmt: &Stmt) -> Self {
    match stmt {
      Stmt::Expr(expr) => expr.into()
    }
  }
}

impl From<&Expr> for PrettyBranch {
  fn from(expr: &Expr) -> Self {
    match expr {
      Expr::Path(path)      => path.into(),
      Expr::Call(call_expr) => call_expr.into()
    }
  }
}

impl From<&CallExpr> for PrettyBranch {
  fn from(call_expr: &CallExpr) -> Self {
    let callee = call_expr.callee.as_ref().into();

    let children = vec![callee];

    let label = with_span("CallExpr", call_expr.span);

    PrettyBranch::branch(label, children)
  }
}

impl From<&CallArg> for PrettyBranch {
  fn from(call_arg: &CallArg) -> Self {
    let value = (&call_arg.value).into();

    let children = vec![value];

    let label = with_span("CallArg", call_arg.span);

    PrettyBranch::branch(label, children)
  }
}


impl From<&UseItem> for PrettyBranch {
  fn from(use_item: &UseItem) -> Self {
    let mut children = vec![];

    for import in &use_item.imported {
      let import = import.into();

      children.push(import);
    }

    let path = (&use_item.path).into();

    children.push(path);

    let label = with_span("UseItem", use_item.span);

    PrettyBranch::branch(label, children)
  }
}

impl From<&UseImport> for PrettyBranch {
  fn from(use_import: &UseImport) -> Self {
    let path = match use_import {
      UseImport::All(_) => 
        PrettyBranch::leaf("All"),
      
      UseImport::Name(path, _) =>
        path.into()
    };

    let span = use_import.span();

    let children = vec![path];

    let label = with_span("Import", span);

    PrettyBranch::branch(label, children)
  }
}


impl From<&Identifier> for PrettyBranch {
  fn from(identifier: &Identifier) -> Self {
    let name = PrettyBranch::leaf(identifier.name.as_ref());

    let children = vec![name];

    let label = with_span("Identifier", identifier.span);

    PrettyBranch::branch(label, children)
  }
}

impl From<&Path> for PrettyBranch {
  fn from(path: &Path) -> Self {
    let mut children = vec![];

    for segment in &path.segments {
      let segment = segment.into();

      children.push(segment);
    }

    let label = with_span("Path", path.span);
    
    PrettyBranch::branch(label, children)
  }
}

impl From<&PathSegment> for PrettyBranch {
  fn from(path_segment: &PathSegment) -> Self {
    let name = (&path_segment.name).into();

    let children = vec![name];

    let label = with_span("PathSegment", path_segment.span);

    PrettyBranch::branch(label, children)
  }
}


/*
  ? Почему копируем по значанию?
  ! Копия здесь дешёвая за счёт размера, 
    который помещается за раз в регистры процессора,
    и позволяет скопировать всё за одну операцию.
*/
impl From<Span> for PrettyBranch {
  fn from(span: Span) -> Self {
    PrettyBranch::leaf(
      format!("{span}")
    )
  }
}

// -- Helpers
fn with_span(name: impl fmt::Display, span: Span) -> String {
  format!("{name} @ {span}")
}
