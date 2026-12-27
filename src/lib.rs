mod task;
use task::TaskList;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "lekha", version = "1.0", about = "Simple to-do app built with Rust")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Add { description: String },
    List,
    Done { id: usize },
    Remove { id: usize },
}

pub fn run(cli: Cli) -> Result<()> {
    let mut tasks = TaskList::load().unwrap_or_default();
    let mut updated = false;

    match cli.command {
        Commands::Add { description } => {
            tasks.add(description);
            updated = true;
        }
        Commands::List => {
            tasks.print();
        }
        Commands::Done { id } => {
            tasks.done(id)?;
            updated = true;
        }
        Commands::Remove { id } => {
            tasks.remove(id)?;
            updated = true;
        }
    }

    if updated {
        tasks.save().context("Failed to save tasks data")?;
    }

    Ok(())
}
