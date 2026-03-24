use anyhow::Result;
use clap::Args;
use std::path::PathBuf;

#[derive(Args)]
pub struct LearnArgs {
    #[arg(short, long = "from", value_delimiter = ' ', help = "Data sources to learn from")]
    pub sources: Vec<String>,
    
    #[arg(short, long, help = "Include only specific file patterns")]
    pub include: Option<Vec<String>>,
    
    #[arg(long, help = "Exclude file patterns")]
    pub exclude: Option<Vec<String>>,
    
    #[arg(long, help = "Force re-learn (ignore cache)")]
    pub force: bool,
}

#[derive(Args)]
pub struct AskArgs {
    #[arg(help = "Question to ask your AI twin")]
    pub question: String,
    
    #[arg(short, long, help = "Additional context (file path or text)")]
    pub context: Option<String>,
    
    #[arg(short, long, help = "Number of similar examples to include")]
    pub examples: Option<usize>,
    
    #[arg(long, help = "Show reasoning process")]
    pub explain: bool,
}

#[derive(Args)]
pub struct ProxyArgs {
    #[arg(short, long, default_value = "3000", help = "Proxy port")]
    pub port: u16,
    
    #[arg(long, help = "Target AI service (claude, openai, ollama)")]
    pub target: Option<String>,
    
    #[arg(long, help = "Inject personality context")]
    pub inject: bool,
}

#[derive(Args)]
pub struct ReplayArgs {
    #[arg(help = "Natural language query about your activity")]
    pub query: String,
    
    #[arg(short, long, help = "Date range (e.g., 'last week', '2024-01-01 to 2024-01-31')")]
    pub range: Option<String>,
    
    #[arg(long, help = "Show full details")]
    pub detailed: bool,
}

pub async fn init_echochamber(path: &str) -> Result<()> {
    use std::fs;
    
    let base = PathBuf::from(path);
    fs::create_dir_all(&base)?;
    
    // Create data directory
    fs::create_dir_all(base.join("data"))?;
    
    // Create config file
    let config = r#"# ECHOCHAMBER Configuration
[data]
path = "./data"

[llm]
provider = "ollama"
model = "llama2"
url = "http://localhost:11434"

[vector]
provider = "local"
dimension = 768

[sync]
enabled = false
encrypt = true
"#;
    fs::write(base.join("echochamber.toml"), config)?;
    
    // Create gitignore
    let gitignore = r#"data/
*.db
*.db-wal
*.db-shm
.env
"#;
    fs::write(base.join(".gitignore"), gitignore)?;
    
    Ok(())
}
