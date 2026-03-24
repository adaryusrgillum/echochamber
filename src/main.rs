use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use tracing::{info, warn};

mod cli;
mod echo;
mod learner;
mod memory;
mod proxy;
mod utils;

use cli::{LearnArgs, AskArgs, ProxyArgs, ReplayArgs};
use learner::Learner;
use echo::EchoEngine;
use memory::{SqliteStore, VectorStore};
use proxy::ProxyServer;

#[derive(Parser)]
#[command(
    name = "echochamber",
    version = env!("CARGO_PKG_VERSION"),
    about = "🧠 Personal AI Twin - Learn your style, answer in your voice",
    long_about = None
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    
    #[arg(short, long, global = true, help = "Enable verbose logging")]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Learn from data sources to build your AI twin
    #[command(name = "learn")]
    Learn(LearnArgs),
    
    /// Ask your AI twin a question
    #[command(name = "ask")]
    Ask(AskArgs),
    
    /// Start proxy mode to intercept AI tool calls
    #[command(name = "proxy")]
    Proxy(ProxyArgs),
    
    /// Replay your activity history
    #[command(name = "replay")]
    Replay(ReplayArgs),
    
    /// Initialize a new echochamber instance
    #[command(name = "init")]
    Init {
        #[arg(short, long, help = "Path to initialize")]
        path: Option<String>,
    },
    
    /// Export all your data
    #[command(name = "export")]
    Export {
        #[arg(short, long, help = "Export format")]
        format: Option<String>,
        #[arg(short, long, help = "Output path")]
        output: String,
    },
    
    /// Delete all your data
    #[command(name = "purge")]
    Purge {
        #[arg(long, help = "Skip confirmation")]
        force: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    // Initialize tracing
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG")
                .unwrap_or_else(|_| if cli.verbose { "debug" } else { "info" }.into())
        )
        .init();
    
    match cli.command {
        Commands::Learn(args) => {
            println!("{}", "🧠 Learning from your data sources...".cyan().bold());
            let learner = Learner::new().await?;
            learner.learn_from_sources(&args.sources).await?;
            println!("{}", "✅ Learning complete!".green().bold());
        }
        
        Commands::Ask(args) => {
            let echo = EchoEngine::new().await?;
            let response = echo.ask(&args.question, args.context.as_deref()).await?;
            println!("\n{}", "🎯 Your AI Twin says:".cyan().bold());
            println!("{}", response);
        }
        
        Commands::Proxy(args) => {
            println!("{}", "🔄 Starting proxy mode...".cyan().bold());
            let proxy = ProxyServer::new(args.port).await?;
            proxy.run().await?;
        }
        
        Commands::Replay(args) => {
            let store = SqliteStore::new().await?;
            let activities = store.replay_query(&args.query).await?;
            
            println!("{}", "📜 Activity Replay:".cyan().bold());
            for activity in activities {
                println!("  {} - {}", activity.timestamp, activity.description);
            }
        }
        
        Commands::Init { path } => {
            let target_path = path.as_deref().unwrap_or(".");
            cli::init_echochamber(target_path).await?;
            println!("{}", format!("✅ Initialized echochamber at {}", target_path).green());
        }
        
        Commands::Export { format, output } => {
            let store = SqliteStore::new().await?;
            store.export(&output, format.as_deref().unwrap_or("json")).await?;
            println!("{}", format!("✅ Exported to {}", output).green());
        }
        
        Commands::Purge { force } => {
            if !force {
                let confirm = dialoguer::Confirm::new()
                    .with_prompt("⚠️  This will DELETE ALL YOUR DATA. Are you sure?")
                    .interact()?;
                
                if !confirm {
                    println!("Aborted.");
                    return Ok(());
                }
            }
            
            let store = SqliteStore::new().await?;
            store.purge_all().await?;
            println!("{}", "🔥 All data purged.".red().bold());
        }
    }
    
    Ok(())
}
