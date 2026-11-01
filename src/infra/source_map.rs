use std::path::PathBuf;
use std::collections::HashMap;
use std::ops::Range;
use std::fs;
use std::io;

use codespan_reporting::files::{ Error as FilesError, Files };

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

  pub fn source_file(&self, file_id: FileId) -> Result<&SourceFile, ()> {
    let source_file = self.files.get(&file_id).ok_or(())?;

    Ok(source_file)
  }

  pub fn file_path(&self, file_id: FileId) -> Result<String, ()> {
    let file_path = &self.source_file(file_id)?.path;

    Ok(file_path.to_string_lossy().to_string())
  }

  pub fn file_source(&self, file_id: FileId) -> Result<&str, ()> {
    Ok(&self.source_file(file_id)?.src)
  }
}

pub struct FilesAdapter<'a>(&'a SourceMap);

impl<'a> FilesAdapter<'a> {
  pub fn new(source_map: &'a SourceMap) -> Self {
    Self(source_map)
  }

  fn line_starts(&self, source: &str) -> Vec<usize> {
    std::iter::once(0)
      .chain(source.match_indices('\n').map(|(i, _)| i + 1))
      .collect()
  }
}

impl<'a> Files<'a> for FilesAdapter<'a> {
  type FileId = FileId;
  type Name   = String;
  type Source = &'a str;

  fn name(&'a self, file_id: Self::FileId) -> Result<Self::Name, FilesError> {
    let name = self.0.file_path(file_id).map_err(|_| FilesError::FileMissing)?;

    Ok(name)
  }

  fn source(&'a self, file_id: Self::FileId) -> Result<Self::Source, FilesError> {
    let source = self.0.file_source(file_id).map_err(|_| FilesError::FileMissing)?;

    Ok(source)
  }

  fn line_index(&'a self, file_id: Self::FileId, byte_index: usize) -> Result<usize, FilesError> {
    let source = self.source(file_id)?;
    let starts = self.line_starts(&source);

    Ok(match starts.binary_search(&byte_index) {
      Ok(line)       => line,
      Err(next_line) => next_line - 1,
    })
  }

  fn line_range(&'a self, file_id: Self::FileId, line_index: usize) -> Result<Range<usize>, FilesError> {
    let source = self.source(file_id)?;
    let starts = self.line_starts(&source);

    let start = *starts
      .get(line_index)
      .ok_or(
        FilesError::LineTooLarge { given: line_index, max: starts.len() - 1 }
      )?;

    let end = starts
      .get(line_index + 1)
      .copied()
      .unwrap_or(source.len());

    Ok(start..end)
  }
}
