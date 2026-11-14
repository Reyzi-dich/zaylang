use std::io;

use crate::infra::pretty_tree::{ PrettyBranch };

use super::TreeRenderer;

pub struct TerminalTreeRenderer<W: io::Write> {
  writer: W,
  ancestors_is_last: Vec<bool>
}

impl<W: io::Write> TerminalTreeRenderer<W> {
  pub fn new(writer: W) -> Self {
    let ancestors_is_last = vec![];

    Self {
      writer,
      ancestors_is_last
    }
  }
}

impl<W: io::Write> TreeRenderer for TerminalTreeRenderer<W> {
  type Error = io::Error;

  fn render_branch(&mut self, branch: &PrettyBranch, is_last: bool) -> Result<(), Self::Error> {
    for &is_parent_last in &self.ancestors_is_last {
      if is_parent_last {
        write!(self.writer, "    ")?;
      } else {
        write!(self.writer, "│   ")?;
      }
    }

    let connector = if is_last { "└── " } else { "├── " };

    match branch {
      PrettyBranch::Branch { label, children } => {
        writeln!(self.writer, "{connector}{label}")?;

        // -- Проваливаемся в детей: пушим текущий is_last в стек предков
        self.ancestors_is_last.push(is_last);
        let len = children.len();
        for (i, child) in children.iter().enumerate() {
          self.render_branch(child, i == len - 1)?;
        }
        // -- Обязательно откатываем стек при выходе обратно вверх
        self.ancestors_is_last.pop();
      }

      PrettyBranch::Leaf(label) => {
        writeln!(self.writer, "{connector}{label}")?;
      }
    }

    Ok(())
  }
}
