use std::fs;
use std::path::PathBuf;
use clap::Parser;

#[derive(Debug, Parser)]
pub struct Args {
    #[arg(short, long)]
    input: PathBuf
}

impl Args {
    pub fn read_input() -> String {
        let args = Self::parse();

        fs::read_to_string(&args.input)
            .unwrap_or_else(|e| panic!("Failed to read {}: {}", args.input.display(), e))
    }
}
