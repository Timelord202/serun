#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![expect(rustdoc::missing_crate_level_docs)]

use clap::{Parser, Subcommand};
use debug::debugger;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Runs the debugger given a path to a .nes file
    Run {
        /// Path to .nes file
        #[arg(short, long, value_name = "FILE")]
        path: PathBuf,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Run { path }) => {
            // TODO display err message if debugger errors out
            let _ = debugger::run_debugger(path.to_owned());
        }
        None => {}
    };
}
