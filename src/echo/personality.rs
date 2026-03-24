use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::memory::SqliteStore;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonalityProfile {
    pub coding_style: CodingStyle,
    pub communication_style: CommunicationStyle,
    pub decision_patterns: Vec<DecisionPattern>,
    pub preferences: HashMap<String, PreferenceValue>,
    pub knowledge_domains: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodingStyle {
    pub preferred_languages: Vec<String>,
    pub naming_conventions: HashMap<String, String>,
    pub patterns: Vec<String>,
    pub complexity_preference: Complexity,
    pub error_handling_style: String,
    pub documentation_level: DocumentationLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Complexity {
    Minimal,
    Simple,
    Moderate,
    Complex,
    Sophisticated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DocumentationLevel {
    None,
    Minimal,
    Moderate,
    Extensive,
    Excessive,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunicationStyle {
    pub formality: Formality,
    pub verbosity: Verbosity,
    pub humor_level: HumorLevel,
    pub emoji_usage: bool,
    pub code_examples_in_replies: bool,
    pub preferred_explanation_depth: ExplanationDepth,
    pub sentence_length_avg: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Formality {
    VeryCasual,
    Casual,
    Neutral,
    Formal,
    VeryFormal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Verbosity {
    Concise,
    Moderate,
    Detailed,
    Verbose,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HumorLevel {
    None,
    Minimal,
    Occasional,
    Frequent,
    Constant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExplanationDepth {
    HighLevel,
    Overview,
    Detailed,
    DeepDive,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionPattern {
    pub context: String,
    pub pattern: String,
    pub frequency: f32,
    pub examples: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PreferenceValue {
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<String>),
}

pub struct PersonalityEngine {
    store: SqliteStore,
}

impl PersonalityEngine {
    pub async fn new() -> Result<Self> {
        Ok(Self {
            store: SqliteStore::new().await?,
        })
    }
    
    pub async fn get_profile(&self,
    ) -> Result<PersonalityProfile> {
        // Extract coding style from stored patterns
        let coding_style = self.extract_coding_style().await?;
        
        // Extract communication style from documents
        let communication_style = self.extract_communication_style().await?;
        
        // Extract decision patterns
        let decision_patterns = self.extract_decision_patterns().await?;
        
        // Get explicit preferences
        let preferences = self.store.get_all_preferences().await?;
        
        // Infer knowledge domains
        let knowledge_domains = self.infer_knowledge_domains().await?;
        
        Ok(PersonalityProfile {
            coding_style,
            communication_style,
            decision_patterns,
            preferences,
            knowledge_domains,
        })
    }
    
    async fn extract_coding_style(&self,
    ) -> Result<CodingStyle> {
        let patterns = self.store.get_code_patterns().await?;
        
        // Count language usage
        let mut language_counts: HashMap<String, usize> = HashMap::new();
        for pattern in &patterns {
            *language_counts.entry(pattern.language.clone()).or_insert(0) += 1;
        }
        
        let mut preferred_languages: Vec<String> = language_counts
            .into_iter()
            .map(|(k, _)| k)
            .collect();
        preferred_languages.sort();
        
        // Infer naming conventions
        let mut naming_conventions = HashMap::new();
        for lang in &preferred_languages {
            let convention = self.infer_naming_convention(lang).await?;
            naming_conventions.insert(lang.clone(), convention);
        }
        
        // Detect patterns
        let pattern_names: Vec<String> = patterns
            .iter()
            .map(|p| p.pattern.clone())
            .collect();
        
        Ok(CodingStyle {
            preferred_languages,
            naming_conventions,
            patterns: pattern_names,
            complexity_preference: Complexity::Moderate, // Default
            error_handling_style: "explicit".to_string(),
            documentation_level: DocumentationLevel::Moderate,
        })
    }
    
    async fn extract_communication_style(
        &self,
    ) -> Result<CommunicationStyle> {
        let stats = self.store.get_writing_stats().await?;
        
        // Determine formality from vocabulary
        let formality = if stats.formal_markers > stats.informal_markers {
            Formality::Formal
        } else if stats.informal_markers > stats.formal_markers {
            Formality::Casual
        } else {
            Formality::Neutral
        };
        
        // Determine verbosity from average response length
        let verbosity = match stats.avg_response_length {
            0..=50 => Verbosity::Concise,
            51..=150 => Verbosity::Moderate,
            151..=300 => Verbosity::Detailed,
            _ => Verbosity::Verbose,
        };
        
        Ok(CommunicationStyle {
            formality,
            verbosity,
            humor_level: HumorLevel::Minimal, // Would need sentiment analysis
            emoji_usage: stats.emoji_count > 0,
            code_examples_in_replies: stats.code_blocks > 0,
            preferred_explanation_depth: ExplanationDepth::Detailed,
            sentence_length_avg: stats.avg_sentence_length,
        })
    }
    
    async fn extract_decision_patterns(
        &self,
    ) -> Result<Vec<DecisionPattern>> {
        // Query past decisions from the database
        let decisions = self.store.get_decisions().await?;
        
        let mut patterns = Vec::new();
        
        // Group decisions by context
        use std::collections::HashMap;
        let mut grouped: HashMap<String, Vec<String>> = HashMap::new();
        
        for decision in decisions {
            grouped.entry(decision.context.clone())
                .or_default()
                .push(decision.choice.clone());
        }
        
        // Create patterns from groups
        for (context, choices) in grouped {
            if choices.len() >= 2 {
                patterns.push(DecisionPattern {
                    context,
                    pattern: self.infer_pattern(&choices),
                    frequency: choices.len() as f32 / decisions.len() as f32,
                    examples: choices.iter().take(3).cloned().collect(),
                });
            }
        }
        
        Ok(patterns)
    }
    
    async fn infer_knowledge_domains(
        &self,
    ) -> Result<Vec<String>> {
        // Infer from code files and documents
        let domains = self.store.get_knowledge_domains().await?;
        Ok(domains)
    }
    
    async fn infer_naming_convention(
        &self,
        language: &str,
    ) -> Result<String> {
        // Analyze stored code for naming patterns
        let convention = match language {
            "rust" | "python" => "snake_case",
            "javascript" | "typescript" => "camelCase",
            "go" => "PascalCase",
            _ => "mixed",
        };
        Ok(convention.to_string())
    }
    
    fn infer_pattern(&self,
        choices: &[impl AsRef<str>],
    ) -> String {
        // Simple pattern inference
        if choices.iter().all(|c| c.as_ref().contains("async")) {
            "prefers_async".to_string()
        } else if choices.iter().all(|c| c.as_ref().contains("Result") || c.as_ref().contains("Option")) {
            "explicit_error_handling".to_string()
        } else {
            "varied".to_string()
        }
    }
}
