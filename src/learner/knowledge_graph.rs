use anyhow::Result;
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::Direction;
use std::collections::HashMap;

pub struct KnowledgeGraph {
    graph: DiGraph<Entity, Relationship>,
    entity_map: HashMap<String, NodeIndex>,
}

#[derive(Debug, Clone)]
pub enum Entity {
    CodeFile {
        path: String,
        language: String,
    },
    Function {
        name: String,
        file_path: String,
        signature: String,
    },
    Concept {
        name: String,
        category: String,
    },
    Decision {
        id: String,
        description: String,
        timestamp: chrono::DateTime<chrono::Utc>,
    },
    Preference {
        key: String,
        value: String,
    },
}

#[derive(Debug, Clone)]
pub enum Relationship {
    Imports,
    Calls,
    Implements,
    DependsOn,
    RelatedTo,
    DecidedAt,
    Prefers,
}

impl KnowledgeGraph {
    pub async fn new() -> Result<Self> {
        Ok(Self {
            graph: DiGraph::new(),
            entity_map: HashMap::new(),
        })
    }
    
    pub fn add_entity(&mut self, entity: Entity) -> NodeIndex {
        let key = self.entity_key(&entity);
        
        if let Some(&idx) = self.entity_map.get(&key) {
            idx
        } else {
            let idx = self.graph.add_node(entity);
            self.entity_map.insert(key, idx);
            idx
        }
    }
    
    pub fn add_relationship(
        &mut self,
        from: NodeIndex,
        to: NodeIndex,
        rel: Relationship,
    ) {
        self.graph.add_edge(from, to, rel);
    }
    
    pub fn get_related(
        &self,
        entity_key: &str,
    ) -> Vec<(&Entity, &Relationship)> {
        let mut results = Vec::new();
        
        if let Some(&idx) = self.entity_map.get(entity_key) {
            // Outgoing relationships
            for edge in self.graph.edges_directed(idx, Direction::Outgoing) {
                if let Some(target) = self.graph.node_weight(edge.target()) {
                    results.push((target, edge.weight()));
                }
            }
            
            // Incoming relationships
            for edge in self.graph.edges_directed(idx, Direction::Incoming) {
                if let Some(source) = self.graph.node_weight(edge.source()) {
                    results.push((source, edge.weight()));
                }
            }
        }
        
        results
    }
    
    pub fn find_concepts(&self,
        category: Option<&str>,
    ) -> Vec<&Entity> {
        self.graph.node_weights()
            .filter(|e| matches!(e, Entity::Concept { .. }))
            .filter(|e| {
                if let Some(cat) = category {
                    matches!(e, Entity::Concept { category: c, .. } if c == cat)
                } else {
                    true
                }
            })
            .collect()
    }
    
    pub fn export_graphviz(&self,
    ) -> String {
        use petgraph::dot::{Dot, Config};
        format!("{:?}", Dot::with_config(&self.graph, &[Config::EdgeNoLabel])
        )
    }
    
    fn entity_key(&self, entity: &Entity) -> String {
        match entity {
            Entity::CodeFile { path, .. } => format!("file:{}", path),
            Entity::Function { name, file_path, .. } => format!("func:{}@{}", name, file_path),
            Entity::Concept { name, .. } => format!("concept:{}", name),
            Entity::Decision { id, .. } => format!("decision:{}", id),
            Entity::Preference { key, .. } => format!("pref:{}", key),
        }
    }
}
