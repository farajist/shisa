mod watcher;

use std::path::PathBuf;

use clap::{ Parser, Subcommand };

pub use crate::watcher::watch;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {

    #[arg(short, long, value_name = "FILE")]
    config: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,

}

#[derive(Subcommand)]
enum Commands {
    Watch {
        #[arg(short, long)]
        path: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Watch { path }) => {
            watch::watch(path);
        }
        None => {}
    }
}
