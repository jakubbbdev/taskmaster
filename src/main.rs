use clap::Parser;
use taskmaster::app::TaskMasterApp;
use taskmaster::cli::Cli;
use taskmaster::error::TaskMasterError;

#[tokio::main]
async fn main() -> Result<(), TaskMasterError> {
    let cli = Cli::parse();
    
    let mut app = TaskMasterApp::new()?;
    
    match cli.command {
        taskmaster::cli::Commands::Interactive => {
            app.run_interactive().await?;
        }
        taskmaster::cli::Commands::Add { title, description, priority, tags, deadline } => {
            app.add_task(title, description, priority, tags, deadline).await?;
        }
        taskmaster::cli::Commands::List { filter, sort } => {
            app.list_tasks(filter.into(), sort.into()).await?;
        }
        taskmaster::cli::Commands::Complete { id } => {
            app.complete_task(id).await?;
        }
        taskmaster::cli::Commands::Delete { id } => {
            app.delete_task(id).await?;
        }
        taskmaster::cli::Commands::Stats => {
            app.show_stats().await?;
        }
    }
    
    Ok(())
} 