use anyhow::Result;
use std::path::Path;
use walkdir::WalkDir;

use crate::memory::{SqliteStore, VectorStore};

pub struct CodebaseLearner;

#[derive(Debug, Clone)]
pub struct CodeFile {
    pub path: String,
    pub language: String,
    pub content: String,
    pub ast_summary: Option<String>,
    pub imports: Vec<String>,
    pub exports: Vec<String>,
}

impl CodebaseLearner {
    pub fn new() -> Self {
        Self
    }
    
    pub async fn learn(
        &self,
        root: &Path,
        store: &SqliteStore,
        vectors: &VectorStore,
    ) -> Result<()> {
        let files = self.discover_files(root)?;
        
        println!("  Found {} code files", files.len());
        
        for file in files {
            // Extract patterns and structure
            let analysis = self.analyze_code(&file)?;
            
            // Store in SQLite
            store.store_code_file(&file, &analysis).await?;
            
            // Index for vector search
            vectors.index_code(&file, &analysis).await?;
            
            // Extract patterns for personality
            self.extract_patterns(&file, &analysis, store).await?;
        }
        
        // Build relationships between files
        self.build_code_graph(root, store).await?;
        
        Ok(())
    }
    
    fn discover_files(&self,
        root: &Path,
    ) -> Result<Vec<CodeFile>> {
        let mut files = Vec::new();
        
        for entry in WalkDir::new(root)
            .follow_links(true)
            .into_iter()
            .filter_entry(|e| !self.is_ignored(e))
        {
            let entry = entry?;
            if entry.file_type().is_file() {
                if let Some(lang) = self.detect_language(entry.path()) {
                    let content = std::fs::read_to_string(entry.path()).unwrap_or_default();
                    
                    files.push(CodeFile {
                        path: entry.path().to_string_lossy().to_string(),
                        language: lang,
                        content,
                        ast_summary: None,
                        imports: Vec::new(),
                        exports: Vec::new(),
                    });
                }
            }
        }
        
        Ok(files)
    }
    
    fn is_ignored(&self,
        entry: &walkdir::DirEntry,
    ) -> bool {
        let name = entry.file_name().to_string_lossy();
        let ignored = [
            "node_modules",
            "target",
            ".git",
            "dist",
            "build",
            "__pycache__",
            ".venv",
            "vendor",
        ];
        ignored.contains(&name.as_ref())
    }
    
    fn detect_language(
        &self,
        path: &Path,
    ) -> Option<String> {
        let ext = path.extension()?.to_str()?;
        
        match ext {
            "rs" => Some("rust".to_string()),
            "py" => Some("python".to_string()),
            "js" | "jsx" => Some("javascript".to_string()),
            "ts" | "tsx" => Some("typescript".to_string()),
            "go" => Some("go".to_string()),
            "java" => Some("java".to_string()),
            "cpp" | "cc" | "cxx" | "hpp" => Some("cpp".to_string()),
            "c" | "h" => Some("c".to_string()),
            "rb" => Some("ruby".to_string()),
            _ => None,
        }
    }
    
    fn analyze_code(
        &self,
        file: &CodeFile,
    ) -> Result<CodeAnalysis> {
        let mut analysis = CodeAnalysis {
            complexity: 0,
            patterns: Vec::new(),
            naming_style: None,
            error_handling: Vec::new(),
        };
        
        // Simple pattern detection (would use tree-sitter in production)
        match file.language.as_str() {
            "rust" => {
                analysis.patterns.extend(self.detect_rust_patterns(file));
                analysis.naming_style = Some(self.detect_naming_style(&file.content, "snake_case"));
            }
            "python" => {
                analysis.patterns.extend(self.detect_python_patterns(file));
                analysis.naming_style = Some(self.detect_naming_style(&file.content, "snake_case"));
            }
            "javascript" | "typescript" => {
                analysis.patterns.extend(self.detect_js_patterns(file));
                analysis.naming_style = Some(self.detect_naming_style(&file.content, "camelCase"));
            }
            "go" => {
                analysis.naming_style = Some(self.detect_naming_style(&file.content, "PascalCase"));
            }
            _ => {}
        }
        
        Ok(analysis)
    }
    
    fn detect_rust_patterns(
        &self,
        file: &CodeFile,
    ) -> Vec<String> {
        let mut patterns = Vec::new();
        let content = &file.content;
        
        if content.contains("Result<") {
            patterns.push("explicit_error_handling".to_string());
        }
        if content.contains("async ") {
            patterns.push("async_await".to_string());
        }
        if content.contains("tokio") {
            patterns.push("tokio_runtime".to_string());
        }
        if content.contains("#[") {
            patterns.push("procedural_macros".to_string());
        }
        if content.contains("unsafe ") {
            patterns.push("unsafe_code".to_string());
        }
        if content.contains("impl Trait") || content.contains("<impl ") {
            patterns.push("impl_trait".to_string());
        }
        
        patterns
    }
    
    fn detect_python_patterns(
        &self,
        file: &CodeFile,
    ) -> Vec<String> {
        let mut patterns = Vec::new();
        let content = &file.content;
        
        if content.contains("async def") {
            patterns.push("async_functions".to_string());
        }
        if content.contains("type hints") || content.contains(": ") {
            patterns.push("type_hints".to_string());
        }
        if content.contains("dataclass") {
            patterns.push("dataclasses".to_string());
        }
        if content.contains("try:") && content.contains("except") {
            patterns.push("exception_handling".to_string());
        }
        if content.contains("list comprehension") || content.contains("[x for x in") {
            patterns.push("list_comprehensions".to_string());
        }
        
        patterns
    }
    
    fn detect_js_patterns(
        &self,
        file: &CodeFile,
    ) -> Vec<String> {
        let mut patterns = Vec::new();
        let content = &file.content;
        
        if content.contains("async ") || content.contains("await ") {
            patterns.push("async_await".to_string());
        }
        if content.contains("=>") {
            patterns.push("arrow_functions".to_string());
        }
        if content.contains("const ") || content.contains("let ") {
            patterns.push("modern_js".to_string());
        }
        if content.contains("Promise") {
            patterns.push("promises".to_string());
        }
        if content.contains("import ") {
            patterns.push("es_modules".to_string());
        }
        
        patterns
    }
    
    fn detect_naming_style(
        &self,
        content: &str,
        expected: &str,
    ) -> String {
        // Simplified detection
        expected.to_string()
    }
    
    async fn extract_patterns(
        &self,
        file: &CodeFile,
        analysis: &CodeAnalysis,
        store: &SqliteStore,
    ) -> Result<()> {
        // Store patterns as personality traits
        for pattern in &analysis.patterns {
            store.store_pattern(&file.language, pattern, &file.path).await?;
        }
        
        Ok(())
    }
    
    async fn build_code_graph(
        &self,
        _root: &Path,
        _store: &SqliteStore,
    ) -> Result<()> {
        // Build import/export graph
        // TODO: Implement graph construction
        Ok(())
    }
}

#[derive(Debug)]
pub struct CodeAnalysis {
    pub complexity: u32,
    pub patterns: Vec<String>,
    pub naming_style: Option<String>,
    pub error_handling: Vec<String>,
}
