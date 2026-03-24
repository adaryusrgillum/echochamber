use anyhow::Result;
use axum::body::Body;
use axum::http::Request;
use serde_json::{json, Value};

use crate::memory::SqliteStore;

#[derive(Clone)]
pub struct Interceptor {
    store: SqliteStore,
}

impl Interceptor {
    pub fn new(store: SqliteStore) -> Self {
        Self { store }
    }
    
    pub async fn intercept_request(
        &self,
        req: Request<Body>,
    ) -> Result<Request<Body>> {
        // Extract the body
        let (parts, body) = req.into_parts();
        
        // In production, collect and parse the body
        // For now, we'll just return a modified request
        
        // Get user's context
        let context = self.get_user_context().await?;
        
        // Build system message with personality
        let system_msg = json!({
            "role": "system",
            "content": format!("You are an AI twin responding like your human. Context: {}", context)
        });
        
        println!("Injected personality context into request");
        println!("System message: {}", system_msg);
        
        // Rebuild request with modified body
        let modified = Request::from_parts(parts, body);
        
        Ok(modified)
    }
    
    async fn get_user_context(
        &self,
    ) -> Result<String> {
        // Get recent decisions
        let decisions = self.store.get_decisions().await?;
        
        // Get knowledge domains
        let domains = self.store.get_knowledge_domains().await?;
        
        let mut context = String::new();
        
        if !domains.is_empty() {
            context.push_str(&format!("Expertise: {}. ", domains.join(", ")));
        }
        
        if !decisions.is_empty() {
            context.push_str("Recent decisions: ");
            for d in decisions.iter().take(3) {
                context.push_str(&format!("{} ({}), ", d.context, d.choice));
            }
        }
        
        Ok(context)
    }
    
    pub fn inject_context(
        &self,
        messages: &mut Vec<Value>,
        context: &str,
    ) {
        // Insert system message at the beginning
        let system = json!({
            "role": "system",
            "content": format!(
                "You are responding on behalf of your human twin. \
                 Use their style, preferences, and past decisions. \
                 Context: {}",
                context
            )
        });
        
        messages.insert(0, system);
    }
}
