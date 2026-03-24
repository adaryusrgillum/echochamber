use anyhow::Result;
use chrono::{DateTime, Utc};
use sqlx::{sqlite::SqlitePoolOptions, Pool, Sqlite};
use std::collections::HashMap;

use crate::learner::{CodeFile, documents::Document};
use super::{CodePattern, DecisionRecord, WritingStats, Activity};

pub struct SqliteStore {
    pool: Pool<Sqlite>,
}

impl SqliteStore {
    pub async fn new() -> Result<Self> {
        let db_path = std::env::var("ECHOCHAMBER_DB")
            .unwrap_or_else(|_| "echochamber.db".to_string());
        
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect(&format!("sqlite:{}", db_path))
            .await?;
        
        let store = Self { pool };
        store.init_schema().await?;
        
        Ok(store)
    }
    
    async fn init_schema(&self,
    ) -> Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS documents (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                path TEXT UNIQUE NOT NULL,
                doc_type TEXT NOT NULL,
                title TEXT,
                content_hash TEXT NOT NULL,
                word_count INTEGER,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                modified_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            );
            "#
        )
        .execute(&self.pool)
        .await?;
        
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS code_files (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                path TEXT UNIQUE NOT NULL,
                language TEXT NOT NULL,
                content_hash TEXT NOT NULL,
                complexity INTEGER,
                naming_style TEXT,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            );
            "#
        )
        .execute(&self.pool)
        .await?;
        
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS patterns (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                language TEXT,
                pattern_name TEXT NOT NULL,
                file_path TEXT NOT NULL,
                frequency INTEGER DEFAULT 1,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                UNIQUE(language, pattern_name, file_path)
            );
            "#
        )
        .execute(&self.pool)
        .await?;
        
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS writing_style (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                document_path TEXT UNIQUE NOT NULL,
                avg_sentence_length INTEGER,
                style_classification TEXT,
                analyzed_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            );
            "#
        )
        .execute(&self.pool)
        .await?;
        
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS decisions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                context TEXT NOT NULL,
                choice TEXT NOT NULL,
                reasoning TEXT,
                timestamp TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            );
            "#
        )
        .execute(&self.pool)
        .await?;
        
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS interactions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                question TEXT NOT NULL,
                response TEXT NOT NULL,
                timestamp TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            );
            "#
        )
        .execute(&self.pool)
        .await?;
        
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS preferences (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                key TEXT UNIQUE NOT NULL,
                value TEXT NOT NULL,
                value_type TEXT NOT NULL,
                updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            );
            "#
        )
        .execute(&self.pool)
        .await?;
        
        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_patterns_language ON patterns(language);
            CREATE INDEX IF NOT EXISTS idx_decisions_context ON decisions(context);
            CREATE INDEX IF NOT EXISTS idx_interactions_timestamp ON interactions(timestamp);
            "#
        )
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    pub async fn store_document(
        &self,
        doc: &Document,
    ) -> Result<()> {
        use sha2::{Sha256, Digest};
        
        let mut hasher = Sha256::new();
        hasher.update(&doc.content);
        let content_hash = format!("{:x}", hasher.finalize());
        
        sqlx::query(
            r#"
            INSERT OR REPLACE INTO documents (path, doc_type, title, content_hash, word_count)
            VALUES (?1, ?2, ?3, ?4, ?5)
            "#
        )
        .bind(&doc.path)
        .bind(format!("{:?}", doc.doc_type))
        .bind(doc.title.as_ref())
        .bind(&content_hash)
        .bind(doc.metadata.word_count as i64)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    pub async fn store_code_file(
        &self,
        file: &CodeFile,
        analysis: &crate::learner::codebase::CodeAnalysis,
    ) -> Result<()> {
        use sha2::{Sha256, Digest};
        
        let mut hasher = Sha256::new();
        hasher.update(&file.content);
        let content_hash = format!("{:x}", hasher.finalize());
        
        sqlx::query(
            r#"
            INSERT OR REPLACE INTO code_files (path, language, content_hash, complexity, naming_style)
            VALUES (?1, ?2, ?3, ?4, ?5)
            "#
        )
        .bind(&file.path)
        .bind(&file.language)
        .bind(&content_hash)
        .bind(analysis.complexity as i64)
        .bind(analysis.naming_style.as_ref())
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    pub async fn store_pattern(
        &self,
        language: &str,
        pattern: &str,
        file_path: &str,
    ) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO patterns (language, pattern_name, file_path, frequency)
            VALUES (?1, ?2, ?3, 1)
            ON CONFLICT(language, pattern_name, file_path) DO UPDATE SET
            frequency = frequency + 1
            "#
        )
        .bind(language)
        .bind(pattern)
        .bind(file_path)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    pub async fn store_writing_style(
        &self,
        document_path: &str,
        avg_sentence_length: usize,
        style: &str,
    ) -> Result<()> {
        sqlx::query(
            r#"
            INSERT OR REPLACE INTO writing_style (document_path, avg_sentence_length, style_classification)
            VALUES (?1, ?2, ?3)
            "#
        )
        .bind(document_path)
        .bind(avg_sentence_length as i64)
        .bind(style)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    pub async fn store_interaction(
        &self,
        question: &str,
        response: &str,
    ) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO interactions (question, response)
            VALUES (?1, ?2)
            "#
        )
        .bind(question)
        .bind(response)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    pub async fn get_code_patterns(&self,
    ) -> Result<Vec<CodePattern>> {
        let rows = sqlx::query_as::<(String, String, String, i64)>(
            "SELECT language, pattern_name, file_path, frequency FROM patterns"
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(rows.into_iter()
            .map(|(lang, pat, path, freq)| CodePattern {
                language: lang,
                pattern: pat,
                file_path: path,
                frequency: freq as usize,
            })
            .collect())
    }
    
    pub async fn get_writing_stats(&self,
    ) -> Result<WritingStats> {
        let avg_sentence: i64 = sqlx::query_scalar(
            "SELECT COALESCE(AVG(avg_sentence_length), 0) FROM writing_style"
        )
        .fetch_one(&self.pool)
        .await?;
        
        // Simplified stats - would be more sophisticated in production
        Ok(WritingStats {
            avg_sentence_length: avg_sentence as usize,
            formal_markers: 0,
            informal_markers: 0,
            avg_response_length: 150,
            emoji_count: 0,
            code_blocks: 0,
        })
    }
    
    pub async fn get_decisions(&self,
    ) -> Result<Vec<DecisionRecord>> {
        let rows = sqlx::query_as::<(String, String, String, Option<String>)>(
            "SELECT context, choice, timestamp, reasoning FROM decisions ORDER BY timestamp DESC"
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(rows.into_iter()
            .filter_map(|(ctx, choice, ts, reason)| {
                let timestamp = DateTime::parse_from_rfc3339(&ts).ok()?.with_timezone(&Utc);
                Some(DecisionRecord {
                    context: ctx,
                    choice,
                    timestamp,
                    reasoning: reason,
                })
            })
            .collect())
    }
    
    pub async fn find_similar_decisions(
        &self,
        _query: &str,
    ) -> Result<Vec<DecisionRecord>> {
        // Would use vector search in production
        self.get_decisions().await
    }
    
    pub async fn get_all_preferences(&self,
    ) -> Result<HashMap<String, super::super::echo::personality::PreferenceValue>> {
        let rows = sqlx::query_as::<(String, String, String)>(
            "SELECT key, value, value_type FROM preferences"
        )
        .fetch_all(&self.pool)
        .await?;
        
        let mut prefs = HashMap::new();
        for (key, value, value_type) in rows {
            let pref_val = match value_type.as_str() {
                "bool" => super::super::echo::personality::PreferenceValue::Bool(value == "true"),
                "number" => super::super::echo::personality::PreferenceValue::Number(
                    value.parse().unwrap_or(0.0)
                ),
                "list" => super::super::echo::personality::PreferenceValue::List(
                    value.split(',').map(|s| s.to_string()).collect()
                ),
                _ => super::super::echo::personality::PreferenceValue::Text(value),
            };
            prefs.insert(key, pref_val);
        }
        
        Ok(prefs)
    }
    
    pub async fn get_knowledge_domains(&self,
    ) -> Result<Vec<String>> {
        let languages: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT language FROM code_files"
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(languages)
    }
    
    pub async fn replay_query(
        &self,
        _query: &str,
    ) -> Result<Vec<Activity>> {
        let rows = sqlx::query_as::<(String, String, String)>(
            r#"
            SELECT path as description, doc_type, created_at as timestamp 
            FROM documents 
            ORDER BY created_at DESC 
            LIMIT 50
            "#
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(rows.into_iter()
            .filter_map(|(desc, doc_type, ts)| {
                let timestamp = DateTime::parse_from_rfc3339(&ts).ok()?.with_timezone(&Utc);
                Some(Activity {
                    timestamp,
                    description: desc,
                    doc_type,
                })
            })
            .collect())
    }
    
    pub async fn export(
        &self,
        output: &str,
        format: &str,
    ) -> Result<()> {
        match format {
            "json" => {
                let json = self.export_to_json().await?;
                std::fs::write(output, json)?;
            }
            "csv" => {
                // Export to CSV
                println!("CSV export not yet implemented");
            }
            _ => anyhow::bail!("Unsupported format: {}", format),
        }
        
        Ok(())
    }
    
    async fn export_to_json(&self,
    ) -> Result<String> {
        // Gather all data
        let documents: Vec<( String, String, Option<String>, i64 ) > = sqlx::query_as(
            "SELECT path, doc_type, title, word_count FROM documents"
        )
        .fetch_all(&self.pool)
        .await?;
        
        let patterns = self.get_code_patterns().await?;
        
        #[derive(serde::Serialize)]
        struct Export {
            exported_at: String,
            documents: Vec<( String, String, Option<String>, i64 )>,
            patterns: Vec<CodePattern>,
        }
        
        let export = Export {
            exported_at: Utc::now().to_rfc3339(),
            documents,
            patterns,
        };
        
        Ok(serde_json::to_string_pretty(&export)?)
    }
    
    pub async fn purge_all(&self,
    ) -> Result<()> {
        sqlx::query("DELETE FROM documents").execute(&self.pool).await?;
        sqlx::query("DELETE FROM code_files").execute(&self.pool).await?;
        sqlx::query("DELETE FROM patterns").execute(&self.pool).await?;
        sqlx::query("DELETE FROM writing_style").execute(&self.pool).await?;
        sqlx::query("DELETE FROM decisions").execute(&self.pool).await?;
        sqlx::query("DELETE FROM interactions").execute(&self.pool).await?;
        sqlx::query("DELETE FROM preferences").execute(&self.pool).await?;
        
        Ok(())
    }
}
