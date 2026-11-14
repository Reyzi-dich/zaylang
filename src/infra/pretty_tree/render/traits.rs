use crate::infra::pretty_tree::{ PrettyTree, PrettyBranch };

pub trait TreeRenderer {
  type Error;

  fn render(&mut self, tree: &PrettyTree) -> Result<(), Self::Error> {
    let branches = tree.branches();
    let len = branches.len();

    for (i, branch) in branches.iter().enumerate() {
      let is_last = i == len - 1;

      self.render_branch(branch, is_last)?;
    }

    Ok(())
  }

  fn render_branch(&mut self, branch: &PrettyBranch, is_last: bool) -> Result<(), Self::Error>;
}
