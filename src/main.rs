mod args;
mod infra;
mod lexer;

use std::process;
use std::fs;

use clap::Parser;

use args::Args;
use lexer::{ tokenize };
use infra::id::{ PkgId, ModId, FileId };
use infra::report::Report;
use infra::diagnostics::Diagnostic;

use crate::infra::source_map;
use crate::infra::source_map::SourceMap;

fn main() {
  let args = Args::parse();

  let source = match fs::read_to_string(&args.source_file_path) {
    Ok(string) => string,

    Err(err) => {
      eprintln!("Failed to read '{}': {err}", args.source_file_path.display());
      process::exit(exitcode::NOINPUT);
    }
  };

  let root_file_id = FileId::new(PkgId::new(0), ModId::new(0));

  let mut source_map = SourceMap::new();
  source_map.add_file(root_file_id, args.source_file_path, source.clone()).unwrap();

  let lexer_output = tokenize(root_file_id, &source);

  if !lexer_output.errors.is_empty() {
    let mut report = Report::new();

    for lexer_error in lexer_output.errors {
      let diagnostic = lexer_error.into();
      report.add(diagnostic);
    }

    report.emit(&source_map);
  }

  if args.dump_tokens {
    println!("Tokens:\n{:?}", lexer_output.tokens);
  }


}

mod exitcode {
  pub const OK:      i32 = 0;
  pub const USAGE:   i32 = 64;
  pub const DATAERR: i32 = 65;
  pub const NOINPUT: i32 = 66;
}
