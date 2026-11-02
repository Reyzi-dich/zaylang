use std::path::PathBuf;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "zay")]
#[command(about = "Zay compiler")]
#[command(version = "0.1.0")]
pub struct Args {
  #[arg(
    help = "Path to the `.zay` source file"
  )]
  pub source_file_path: PathBuf,

  #[arg(
    long   = "tokens", 
    help   = "Dump token stream", 
    action = clap::ArgAction::SetTrue
  )]
  pub dump_tokens: bool,

  #[arg(
    long   = "ast", 
    help   = "Dump AST", 
    action = clap::ArgAction::SetTrue
  )]
  pub dump_ast: bool,
}
