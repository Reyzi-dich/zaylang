mod args;
mod infra;

use clap::Parser;

use args::Args;

fn main() {
  let args = Args::parse();

}
