// Универсальное дерево для красивого вывода в терминал
pub struct PrettyTree {
  branches: Vec<PrettyBranch>
}

/*
  ? Почему ветки называются как `Branch` а не `Node`?
  ! Потому-что для PrettyPrint я хочу сделать отличие 
    от серьёзных деревьев(например, `Ast`) на уровне терминологии,
    также следуя метафоре `дерева` с его `ветками` и `листьями`
*/
pub enum PrettyBranch {
  Branch {
    label:    String,
    children: Vec<PrettyBranch>
  },

  Leaf(String)
}

impl PrettyTree {
  pub fn new() -> Self {
    let branches = vec![];

    Self { branches }
  }

  pub fn add_branch(&mut self, branch: PrettyBranch) {
    self.branches.push(branch);
  }

  pub fn branches(&self) -> &[PrettyBranch] {
    &self.branches
  }
}

impl PrettyBranch {
  pub fn branch(label: impl Into<String>, children: Vec<PrettyBranch>) -> Self {
    let label = label.into();

    Self::Branch {
      label,
      children
    }
  }

  pub fn leaf(label: impl Into<String>) -> Self {
    let label = label.into();

    Self::Leaf(label)
  }
}
