use anyhow::Result;
use std::path::Path;
use walkdir::WalkDir;

use crate::memory::{SqliteStore, VectorStore};

pub struct DocumentLearner;

#[derive(Debug, Clone)]
pub struct Document {
    pub path: String,
    pub doc_type: DocumentType,
    pub title: Option<String>,
    pub content: String,
    pub chunks: Vec<DocumentChunk>,
    pub metadata: DocumentMetadata,
}

#[derive(Debug, Clone)]
pub enum DocumentType {
    Markdown,
    PlainText,
    Pdf,
    Json,
    Yaml,
    Toml,
    Unknown(String),
}

#[derive(Debug, Clone)]
pub struct DocumentChunk {
    pub index: usize,
    pub content: String,
    pub embedding: Option<Vec<f32>>,
}

#[derive(Debug, Clone)]
pub struct DocumentMetadata {
    pub author: Option<String>,
    pub created: Option<chrono::DateTime<chrono::Utc>>,
    pub modified: Option<chrono::DateTime<chrono::Utc>>,
    pub tags: Vec<String>,
    pub word_count: usize,
}

impl DocumentLearner {
    pub fn new() -> Self {
        Self
    }
    
    pub async fn learn_directory(
        &self,
        path: &Path,
        store: &SqliteStore,
        vectors: &VectorStore,
    ) -> Result<()> {
        let documents = self.discover_documents(path)?;
        
        println!("  Found {} documents", documents.len());
        
        for doc in documents {
            self.process_document(&doc, store, vectors).await?;
        }
        
        Ok(())
    }
    
    pub async fn learn_file(
        &self,
        path: &Path,
        store: &SqliteStore,
        vectors: &VectorStore,
    ) -> Result<()> {
        let doc = self.parse_document(path)?;
        self.process_document(&doc, store, vectors).await
    }
    
    fn discover_documents(
        &self,
        root: &Path,
    ) -> Result<Vec<Document>> {
        let mut documents = Vec::new();
        
        for entry in WalkDir::new(root)
            .follow_links(true)
            .into_iter()
            .filter_entry(|e| !self.is_ignored(e))
        {
            let entry = entry?;
            if entry.file_type().is_file() {
                if let Ok(doc) = self.parse_document(entry.path()) {
                    documents.push(doc);
                }
            }
        }
        
        Ok(documents)
    }
    
    fn is_ignored(
        &self,
        entry: &walkdir::DirEntry,
    ) -> bool {
        let name = entry.file_name().to_string_lossy();
        let ignored = [
            ".git",
            "node_modules",
            "target",
        ];
        ignored.contains(&name.as_ref())
    }
    
    fn parse_document(&self,
        path: &Path,
    ) -> Result<Document> {
        let content = std::fs::read_to_string(path)?;
        let doc_type = self.detect_type(path);
        
        let chunks = self.chunk_document(&content);
        
        let metadata = DocumentMetadata {
            author: None,
            created: None,
            modified: None,
            tags: self.extract_tags(&content),
            word_count: content.split_whitespace().count(),
        };
        
        let title = self.extract_title(&content, &doc_type);
        
        Ok(Document {
            path: path.to_string_lossy().to_string(),
            doc_type,
            title,
            content,
            chunks,
            metadata,
        })
    }
    
    fn detect_type(&self,
        path: &Path,
    ) -> DocumentType {
        let ext = path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        
        match ext.to_lowercase().as_str() {
            "md" | "markdown" | "mdx" => DocumentType::Markdown,
            "txt" | "text" => DocumentType::PlainText,
            "pdf" => DocumentType::Pdf,
            "json" => DocumentType::Json,
            "yaml" | "yml" => DocumentType::Yaml,
            "toml" => DocumentType::Toml,
            other => DocumentType::Unknown(other.to_string()),
        }
    }
    
    fn chunk_document(
        &self,
        content: &str,
    ) -> Vec<DocumentChunk> {
        let chunk_size = 1000;
        let overlap = 200;
        
        let mut chunks = Vec::new();
        let chars: Vec<char> = content.chars().collect();
        let mut start = 0;
        let mut index = 0;
        
        while start < chars.len() {
            let end = (start + chunk_size).min(chars.len());
            let chunk_content: String = chars[start..end].iter().collect();
            
            chunks.push(DocumentChunk {
                index,
                content: chunk_content,
                embedding: None,
            });
            
            start = end.saturating_sub(overlap);
            index += 1;
            
            if end == chars.len() {
                break;
            }
        }
        
        chunks
    }
    
    fn extract_title(
        &self,
        content: &str,
        doc_type: &DocumentType,
    ) -> Option<String> {
        match doc_type {
            DocumentType::Markdown => {
                // Look for # Title
                content.lines()
                    .find(|l| l.starts_with("# "))
                    .map(|l| l.trim_start_matches("# ").trim().to_string())
            }
            _ => {
                // First non-empty line
                content.lines()
                    .find(|l| !l.trim().is_empty())
                    .map(|l| l.trim().to_string())
            }
        }
    }
    
    fn extract_tags(
        &self,
        content: &str,
    ) -> Vec<String> {
        let mut tags = Vec::new();
        
        // Simple tag extraction from hashtags
        for word in content.split_whitespace() {
            if word.starts_with('#') && word.len() > 1 {
                let tag = word.trim_start_matches('#')
                    .trim_end_matches(|c: char| !c.is_alphanumeric())
                    .to_string();
                if !tag.is_empty() {
                    tags.push(tag);
                }
            }
        }
        
        tags
    }
    
    async fn process_document(
        &self,
        doc: &Document,
        store: &SqliteStore,
        vectors: &VectorStore,
    ) -> Result<()> {
        // Store document metadata
        store.store_document(doc).await?;
        
        // Index chunks for vector search
        for chunk in &doc.chunks {
            vectors.index_document_chunk(doc, chunk).await?;
        }
        
        // Extract writing style patterns
        self.extract_writing_style(doc, store).await?;
        
        Ok(())
    }
    
    async fn extract_writing_style(
        &self,
        doc: &Document,
        store: &SqliteStore,
    ) -> Result<()> {
        let content = &doc.content;
        
        // Analyze sentence length
        let sentences: Vec<&str> = content.split(['.', '!', '?']).collect();
        let avg_sentence_len = if sentences.is_empty() {
            0
        } else {
            content.len() / sentences.len()
        };
        
        // Detect formality
        let formal_markers = ["therefore", "however", "furthermore", "consequently"];
        let informal_markers = ["gonna", "wanna", "kinda", "yeah"];
        
        let formal_count = formal_markers.iter()
            .map(|m| content.to_lowercase().matches(m).count())
            .sum::<usize>();
        let informal_count = informal_markers.iter()
            .map(|m| content.to_lowercase().matches(m).count())
            .sum::<usize>();
        
        let style = if formal_count > informal_count {
            "formal"
        } else if informal_count > formal_count {
            "informal"
        } else {
            "neutral"
        };
        
        store.store_writing_style(&doc.path, avg_sentence_len, style).await?;
        
        Ok(())
    }
}
