mod args;
mod infra;
mod lexer;
mod ast;
mod parser;

use std::process;
use std::fs;
use std::io;

use clap::Parser;

use args::Args;
use lexer::{ tokenize };
use infra::id::{ PkgId, ModId, FileId };
use infra::report::{ Report, Reportable };
use infra::source_map::SourceMap;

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

    lexer_output.collect_diagnostics(&mut report);

    report.emit(&source_map);
  }

  if args.dump_tokens {
    lexer_output.dump_tokens(io::stdout()).unwrap();
  }


}

mod exitcode {
  pub const OK:      i32 = 0;
  pub const USAGE:   i32 = 64;
  pub const DATAERR: i32 = 65;
  pub const NOINPUT: i32 = 66;
}
