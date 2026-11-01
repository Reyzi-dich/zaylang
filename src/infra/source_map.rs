use std::path::{ Path, PathBuf };
use std::collections::HashMap;
use std::fs;
use std::io;

use super::id::FileId;

pub struct SourceFile {
  pub path: PathBuf,
  pub src:  String,
}

#[derive(Default)]
pub struct SourceMap {
  files: HashMap<FileId, SourceFile>
}

impl SourceMap {
  pub fn new() -> Self {
    let files = HashMap::new();

    Self {
      files
    }
  }

  pub fn add_file(&mut self, file_id: FileId, path: PathBuf) -> io::Result<()> {  
    let src = fs::read_to_string(&path)?;

    let source_file = SourceFile {
      path,
      src,
    };

    self.files.insert(file_id, source_file);

    Ok(())
  }
}
