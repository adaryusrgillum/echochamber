use anyhow::Result;
use std::path::Path;

pub fn get_data_dir() -> Result<std::path::PathBuf> {
    let home = dirs::home_dir()
        .ok_or_else(|| anyhow::anyhow!("Could not find home directory"))?;
    
    let data_dir = home.join(".echochamber");
    std::fs::create_dir_all(&data_dir)?;
    
    Ok(data_dir)
}

pub fn get_config_path() -> Result<std::path::PathBuf> {
    let data_dir = get_data_dir()?;
    Ok(data_dir.join("config.toml"))
}

pub fn get_db_path() -> Result<std::path::PathBuf> {
    let data_dir = get_data_dir()?;
    Ok(data_dir.join("echochamber.db"))
}

pub fn hash_content(content: &str) -> String {
    use sha2::{Sha256, Digest};
    let mut hasher = Sha256::new();
    hasher.update(content);
    format!("{:x}", hasher.finalize())
}

pub fn is_text_file(path: &Path) -> bool {
    let text_extensions = [
        "txt", "md", "rs", "py", "js", "ts", "go", "java", "c", "cpp", "h",
        "rb", "sh", "json", "yaml", "yml", "toml", "html", "css", "xml",
    ];
    
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| text_extensions.contains(&e.to_lowercase().as_str()))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_hash_content() {
        let hash1 = hash_content("hello");
        let hash2 = hash_content("hello");
        let hash3 = hash_content("world");
        
        assert_eq!(hash1, hash2);
        assert_ne!(hash1, hash3);
        assert_eq!(hash1.len(), 64); // SHA256 hex length
    }
    
    #[test]
    fn test_is_text_file() {
        assert!(is_text_file(Path::new("test.rs")));
        assert!(is_text_file(Path::new("test.md")));
        assert!(!is_text_file(Path::new("test.exe")));
        assert!(!is_text_file(Path::new("test.bin")));
    }
}
