use anyhow::Result;
use std::collections::HashMap;

pub mod codebase;
pub mod documents;
pub mod knowledge_graph;

use codebase::CodebaseLearner;
use documents::DocumentLearner;
use knowledge_graph::KnowledgeGraph;
use crate::memory::{SqliteStore, VectorStore};

pub struct Learner {
    codebase: CodebaseLearner,
    documents: DocumentLearner,
    kg: KnowledgeGraph,
    store: SqliteStore,
    vectors: VectorStore,
}

impl Learner {
    pub async fn new() -> Result<Self> {
        Ok(Self {
            codebase: CodebaseLearner::new(),
            documents: DocumentLearner::new(),
            kg: KnowledgeGraph::new().await?,
            store: SqliteStore::new().await?,
            vectors: VectorStore::new().await?,
        })
    }
    
    pub async fn learn_from_sources(&self,
        sources: &[impl AsRef<str>],
    ) -> Result<()> {
        use indicatif::{ProgressBar, ProgressStyle};
        
        let pb = ProgressBar::new(sources.len() as u64);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}")?
                .progress_chars("#>-"),
        );
        
        for source in sources {
            let source_str = source.as_ref();
            pb.set_message(format!("Processing {}", source_str));
            
            if source_str.starts_with("http") {
                // TODO: Web source
                println!("Web sources not yet implemented: {}", source_str);
            } else if source_str.contains("notion") {
                self.learn_from_notion(source_str).await?;
            } else {
                // Treat as local path
                let path = std::path::Path::new(source_str);
                if path.is_dir() {
                    self.learn_from_directory(path).await?;
                } else if path.is_file() {
                    self.learn_from_file(path).await?;
                }
            }
            
            pb.inc(1);
        }
        
        pb.finish_with_message("Done!");
        Ok(())
    }
    
    async fn learn_from_directory(&self,
        path: &std::path::Path,
    ) -> Result<()> {
        // Check if it's a codebase
        if self.is_codebase(path) {
            self.codebase.learn(path, &self.store, &self.vectors).await?;
        } else {
            // Treat as documents
            self.documents.learn_directory(path, &self.store, &self.vectors).await?;
        }
        
        Ok(())
    }
    
    async fn learn_from_file(&self,
        path: &std::path::Path,
    ) -> Result<()> {
        self.documents.learn_file(path, &self.store, &self.vectors).await
    }
    
    async fn learn_from_notion(&self,
        _url: &str,
    ) -> Result<()> {
        println!("Notion integration requires API token. Set ECHOCHAMBER_NOTION_TOKEN.");
        Ok(())
    }
    
    fn is_codebase(&self,
        path: &std::path::Path,
    ) -> bool {
        // Check for common codebase indicators
        let indicators = [
            "Cargo.toml",
            "package.json",
            "go.mod",
            "pyproject.toml",
            "setup.py",
            ".git",
        ];
        
        indicators.iter().any(|i| path.join(i).exists())
    }
}
