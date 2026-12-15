mod file_guard;
mod layers;
mod manifest;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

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
    ReleaseManifest {
        #[arg(long)]
        app: PathBuf,
        #[arg(long)]
        collector: PathBuf,
        #[arg(long)]
        channel: String,
        #[arg(long)]
        notes: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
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
        Commands::ReleaseManifest {
            app,
            collector,
            channel,
            notes,
            out,
        } => manifest::run(manifest::ManifestInput {
            app,
            collector,
            channel,
            notes,
            out,
        })?,
    }

    Ok(())
}
