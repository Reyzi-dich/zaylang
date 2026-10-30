mod args;
mod infra;
mod lexer;

use std::process;
use std::fs;

use clap::Parser;

use args::Args;
use lexer::{ tokenize };
use infra::span::{ PkgId, ModId };

fn main() {
  let args = Args::parse();

  let source = match fs::read_to_string(&args.source_file) {
    Ok(string) => string,

    Err(err) => {
      eprintln!("Failed to read '{}': {err}", args.source_file.display());
      process::exit(exitcode::NOINPUT);
    }
  };

  let root_pkg_id: PkgId = 0;
  let root_mod_id: ModId = 0;

  let lexer_output = tokenize(root_pkg_id, root_mod_id, &source);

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
