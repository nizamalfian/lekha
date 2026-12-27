use clap::{Parser, Subcommand};
mod tasks;
use tasks::{Task, add_task, list_tasks, mark_done, remove_task};

#[derive(Parser)]
#[command(name = "mytodo", version = "1.0", about = "Simple to-do app")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add {
        description: String,
    },
    List,
    Done {
        id: usize,
    },
    Remove {
        id: usize,
    }
}

fn main() {
    let cli = Cli::parse();
    let mut tasks: Vec<Task> = Vec::new();

    match cli.command {
        Commands::Add { description } => {
            add_task(&mut tasks, description);
        }
        Commands::List => {
            list_tasks(&tasks);
        }
        Commands::Done { id } => {
            mark_done(&mut tasks, id);
        }
        Commands::Remove { id } => {
            remove_task(&mut tasks, id);
        }
    }

    add_task(&mut tasks, "Tugas 1".to_string());
    add_task(&mut tasks, "Tugas 2".to_string());
    add_task(&mut tasks, "Tugas 3".to_string());
    mark_done(&mut tasks, 1);
    remove_task(&mut tasks, 2);
    list_tasks(&mut tasks);
}
