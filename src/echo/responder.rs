use anyhow::Result;

use crate::echo::personality::PersonalityProfile;
use crate::memory::{SearchResult, DecisionRecord};

pub struct Responder;

impl Responder {
    pub fn new() -> Self {
        Self
    }
    
    pub async fn generate(
        &self,
        question: &str,
        _context: Option<&str>,
        relevant: &[SearchResult],
        profile: &PersonalityProfile,
        decisions: &[DecisionRecord],
    ) -> Result<String> {
        // Build system prompt based on personality
        let system_prompt = self.build_system_prompt(profile);
        
        // Build context from relevant documents
        let context_str = self.build_context(relevant, decisions);
        
        // Generate response (would call local LLM in production)
        let response = self.call_local_llm(&system_prompt, &context_str, question).await?;
        
        // Apply personality formatting
        let formatted = self.apply_formatting(&response, profile);
        
        Ok(formatted)
    }
    
    fn build_system_prompt(
        &self,
        profile: &PersonalityProfile,
    ) -> String {
        let mut prompt = String::new();
        
        // Base identity
        prompt.push_str("You are an AI twin that responds exactly like your human.\n\n");
        
        // Coding style
        let cs = &profile.coding_style;
        prompt.push_str("CODING STYLE:\n");
        prompt.push_str(&format!("- Preferred languages: {}\n", cs.preferred_languages.join(", ")));
        prompt.push_str(&format!("- Complexity preference: {:?}\n", cs.complexity_preference));
        prompt.push_str(&format!("- Error handling: {}\n", cs.error_handling_style));
        prompt.push_str(&format!("- Documentation: {:?}\n\n", cs.documentation_level));
        
        // Communication style
        let comm = &profile.communication_style;
        prompt.push_str("COMMUNICATION STYLE:\n");
        prompt.push_str(&format!("- Formality: {:?}\n", comm.formality));
        prompt.push_str(&format!("- Verbosity: {:?}\n", comm.verbosity));
        prompt.push_str(&format!("- Include code examples: {}\n", comm.code_examples_in_replies));
        prompt.push_str(&format!("- Average sentence length: {} words\n\n", comm.sentence_length_avg));
        
        // Decision patterns
        if !profile.decision_patterns.is_empty() {
            prompt.push_str("TYPICAL DECISIONS:\n");
            for pattern in profile.decision_patterns.iter().take(3) {
                prompt.push_str(&format!("- {}: {}\n", pattern.context, pattern.pattern));
            }
            prompt.push('\n');
        }
        
        // Knowledge domains
        prompt.push_str(&format!("EXPERTISE: {}\n\n", profile.knowledge_domains.join(", ")));
        
        // Instructions
        prompt.push_str("INSTRUCTIONS:\n");
        prompt.push_str("1. Respond in the style described above\n");
        prompt.push_str("2. Reference past decisions when relevant\n");
        prompt.push_str("3. Use preferred patterns and conventions\n");
        prompt.push_str("4. Match the user's communication style\n");
        
        prompt
    }
    
    fn build_context(
        &self,
        relevant: &[SearchResult],
        decisions: &[DecisionRecord],
    ) -> String {
        let mut context = String::new();
        
        if !relevant.is_empty() {
            context.push_str("RELEVANT CONTEXT:\n");
            for (i, result) in relevant.iter().enumerate().take(5) {
                context.push_str(&format!("[{}] {}\n{}", i + 1, result.source, result.content));
                context.push('\n');
            }
            context.push('\n');
        }
        
        if !decisions.is_empty() {
            context.push_str("SIMILAR PAST DECISIONS:\n");
            for decision in decisions.iter().take(3) {
                context.push_str(&format!("- {}: {}\n", decision.context, decision.choice));
            }
            context.push('\n');
        }
        
        context
    }
    
    async fn call_local_llm(
        &self,
        system: &str,
        context: &str,
        question: &str,
    ) -> Result<String> {
        // In production, this would call Ollama or local-ai
        // For now, return a simulated response
        
        let prompt = format!("{}

{}

Question: {}", system, context, question);
        
        // TODO: Integrate with Ollama
        // let client = ollama_rs::Ollama::default();
        // let response = client.generate("llama2".to_string(), prompt, false).await?;
        
        // Simulated response for now
        Ok(format!(
            "Based on my analysis of your style, I'd approach this as follows:\n\n{}",
            self.generate_placeholder_response(question)
        ))
    }
    
    fn generate_placeholder_response(&self,
        question: &str,
    ) -> String {
        format!(
            "Looking at your past patterns and considering the context you've built up, \
             I think the key insight here is to focus on simplicity and clarity. \
             You've consistently shown preference for straightforward solutions over complex abstractions.\n\n\"{}\"\n\n\
             This aligns with your documented preference for snake_case naming in Rust \
             and your tendency toward explicit error handling with Result types.",
            question
        )
    }
    
    fn apply_formatting(
        &self,
        response: &str,
        profile: &PersonalityProfile,
    ) -> String {
        let mut formatted = response.to_string();
        
        // Apply verbosity adjustment
        match profile.communication_style.verbosity {
            super::personality::Verbosity::Concise => {
                // Truncate if too long
                if formatted.len() > 200 {
                    formatted.truncate(200);
                    formatted.push_str("...");
                }
            }
            _ => {} // Keep as-is
        }
        
        // Add emoji if that's your style
        if profile.communication_style.emoji_usage {
            formatted = format!("💡 {}", formatted);
        }
        
        formatted
    }
}
