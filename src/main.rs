mod args;
mod infra;
mod lexer;

use std::process;
use std::fs;

use clap::Parser;

use args::Args;
use lexer::{ tokenize };
use infra::id::{ PkgId, ModId, FileId };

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

  let lexer_output = tokenize(root_file_id, &source);

  if !lexer_output.errors.is_empty() {
    eprintln!("Errors:\n{:?}", lexer_output.errors)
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
