use std::fmt;

// -- PkgId
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PkgId(u32);

impl PkgId {
  pub const fn new(id: u32) -> Self {
    Self(id)
  }
}

impl fmt::Display for PkgId {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

// -- ModId
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ModId(u32);

impl ModId {
  pub const fn new(id: u32) -> Self {
    Self(id)
  }
}

impl fmt::Display for ModId {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

// -- FileId
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct FileId(PkgId, ModId);

impl FileId {
  pub const fn new(
    pkg_id: PkgId,
    mod_id: ModId
  ) -> Self {
    Self(
      pkg_id,
      mod_id
    )
  }

  pub fn pkg_id(&self) -> PkgId {
    self.0
  }

  pub fn mod_id(&self) -> ModId {
    self.1
  }
}

impl fmt::Display for FileId {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}:{}", self.0, self.1)
  }
}
