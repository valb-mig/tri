mod cli;
mod words;

use std::process::ExitCode;

fn main() -> ExitCode {
    cli::run()
}
