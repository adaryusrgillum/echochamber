use anyhow::Result;

pub mod personality;
pub mod responder;

use personality::PersonalityEngine;
use responder::Responder;
use crate::memory::{SqliteStore, VectorStore};

pub struct EchoEngine {
    personality: PersonalityEngine,
    responder: Responder,
    store: SqliteStore,
    vectors: VectorStore,
}

impl EchoEngine {
    pub async fn new() -> Result<Self> {
        Ok(Self {
            personality: PersonalityEngine::new().await?,
            responder: Responder::new(),
            store: SqliteStore::new().await?,
            vectors: VectorStore::new().await?,
        })
    }
    
    pub async fn ask(
        &self,
        question: &str,
        context: Option<&str>,
    ) -> Result<String> {
        // 1. Retrieve relevant context
        let relevant = self.vectors.find_similar(question, 5).await?;
        
        // 2. Get personality profile
        let profile = self.personality.get_profile().await?;
        
        // 3. Find similar past decisions
        let similar_decisions = self.store.find_similar_decisions(question).await?;
        
        // 4. Generate response
        let response = self.responder.generate(
            question,
            context,
            &relevant,
            &profile,
            &similar_decisions,
        ).await?;
        
        // 5. Store this interaction
        self.store.store_interaction(question, &response).await?;
        
        Ok(response)
    }
}
