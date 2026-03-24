use anyhow::Result;

pub mod sqlite;
pub mod vectors;

pub use sqlite::SqliteStore;
pub use vectors::VectorStore;

#[derive(Debug, Clone)]
pub struct SearchResult {
    pub source: String,
    pub content: String,
    pub score: f32,
    pub doc_type: String,
}

#[derive(Debug, Clone)]
pub struct Activity {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub description: String,
    pub doc_type: String,
}

#[derive(Debug, Clone)]
pub struct DecisionRecord {
    pub context: String,
    pub choice: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub reasoning: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CodePattern {
    pub language: String,
    pub pattern: String,
    pub file_path: String,
    pub frequency: usize,
}

#[derive(Debug, Clone)]
pub struct WritingStats {
    pub avg_sentence_length: usize,
    pub formal_markers: usize,
    pub informal_markers: usize,
    pub avg_response_length: usize,
    pub emoji_count: usize,
    pub code_blocks: usize,
}
