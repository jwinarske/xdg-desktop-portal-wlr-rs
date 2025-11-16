use clap::{Parser, Subcommand};
use anyhow::Result;

#[derive(Parser)]
#[command(name = "xdg-desktop-portal-wlr-rs")]
#[command(about = "A Rust implementation of xdg-desktop-portal-wlr", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the portal daemon
    Daemon,
    /// Take a screenshot
    Screenshot,
    /// Start a screencast
    Screencast,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Daemon => {
            println!("Starting xdg-desktop-portal-wlr-rs daemon...");
            println!("Daemon running (stub implementation)");
            Ok(())
        }
        Commands::Screenshot => {
            println!("Taking screenshot...");
            println!("Screenshot saved (stub implementation)");
            Ok(())
        }
        Commands::Screencast => {
            println!("Starting screencast...");
            println!("Screencast started (stub implementation)");
            Ok(())
        }
    }
}
