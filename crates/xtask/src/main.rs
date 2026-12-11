mod file_guard;
mod layers;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "xtask", about = "Median workspace automation and guards")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Layers,
    FileGuard,
    Ci,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Layers => layers::run()?,
        Commands::FileGuard => file_guard::run()?,
        Commands::Ci => {
            layers::run()?;
            file_guard::run()?;
            println!("ci: all static guards passed");
        }
    }

    Ok(())
}
