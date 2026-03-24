# Architecture Overview

## High-Level Design

```
┌─────────────────────────────────────────────────────────────────────────┐
│                              CLI Layer                                    │
│  ┌────────────┐  ┌────────────┐  ┌────────────┐  ┌────────────────────┐ │
│  │   Learn    │  │    Ask     │  │   Proxy    │  │      Replay        │ │
│  │  Command   │  │  Command   │  │  Command   │  │     Command        │ │
│  └─────┬──────┘  └─────┬──────┘  └─────┬──────┘  └─────────┬──────────┘ │
└────────┼───────────────┼───────────────┼───────────────────┼────────────┘
         │               │               │                   │
         └───────────────┴───────┬───────┴───────────────────┘
                                 │
                    ┌────────────┴────────────┐
                    │     Core Services       │
                    │  ┌─────────────────┐    │
                    │  │ Learner Engine  │    │
                    │  │  - Codebase     │    │
                    │  │  - Documents    │    │
                    │  │  - Knowledge    │    │
                    │  └─────────────────┘    │
                    │  ┌─────────────────┐    │
                    │  │  Echo Engine    │    │
                    │  │  - Personality  │    │
                    │  │  - Responder    │    │
                    │  └─────────────────┘    │
                    │  ┌─────────────────┐    │
                    │  │  Proxy Server   │    │
                    │  │  - Interceptor  │    │
                    │  └─────────────────┘    │
                    └────────────┬────────────┘
                                 │
         ┌───────────────────────┼───────────────────────┐
         │                       │                       │
┌────────┴────────┐    ┌────────┴────────┐    ┌────────┴────────┐
│  SQLite Store   │    │  Vector Store   │    │  Local LLM      │
│  - Documents    │    │  - Embeddings   │    │  - Ollama       │
│  - Code files   │    │  - Similarity   │    │  - Prompts      │
│  - Patterns     │    │  - Search       │    │  - Generation   │
│  - Decisions    │    │                 │    │                 │
└─────────────────┘    └─────────────────┘    └─────────────────┘
```

## Module Breakdown

### `learner/`

The learning pipeline ingests data and extracts patterns:

**`codebase.rs`**
- Discovers files using `walkdir`
- Detects languages by extension
- Extracts patterns (async, error handling, etc.)
- Analyzes naming conventions
- Future: Tree-sitter AST parsing

**`documents.rs`**
- Parses Markdown, text, JSON, YAML
- Chunks documents for vector storage
- Extracts tags from hashtags
- Analyzes writing style (sentence length, formality)

**`knowledge_graph.rs`**
- Petgraph-based directed graph
- Entities: CodeFile, Function, Concept, Decision, Preference
- Relationships: Imports, Calls, Implements, DependsOn
- Enables "why did I choose X?" queries

### `echo/`

The response generation engine:

**`personality.rs`**
- Extracts `CodingStyle` from stored patterns
- Extracts `CommunicationStyle` from writing stats
- Builds `PersonalityProfile` with preferences
- Infers knowledge domains from codebase

**`responder.rs`**
- Builds system prompt from personality
- Retrieves relevant context from vector store
- Finds similar past decisions
- Calls local LLM (Ollama integration)
- Formats response to match user's style

### `memory/`

Storage abstraction layer:

**`sqlite.rs`**
- SQLx-based async SQLite
- Tables: documents, code_files, patterns, writing_style, decisions, interactions, preferences
- Methods for CRUD + analysis queries
- Export to JSON/CSV
- One-command purge

**`vectors.rs`**
- Abstraction over embedding backends
- Placeholder implementation using hash-based "embeddings"
- Future: Qdrant/Milvus integration
- Local embedding model support

### `proxy/`

HTTP interception layer:

**`interceptor.rs`**
- Inspects incoming requests
- Injects personality context as system message
- Logs interactions for learning

**`mod.rs`**
- Axum-based HTTP server
- Routes: `/health`, `/v1/chat/completions`, catch-all proxy
- State management for shared resources

## Data Flow

### Learning Flow

```
User runs: echochamber learn --from ./src

1. Discover files
   └── Walk directory tree
   └── Filter by include/exclude patterns

2. Parse files
   ├── Code files → AST analysis (future)
   └── Documents → Chunking

3. Extract patterns
   ├── Detect language-specific patterns
   └── Analyze naming conventions

4. Store
   ├── SQLite: metadata, patterns
   └── Vector store: embeddings

5. Build knowledge graph
   └── Link related concepts
```

### Query Flow

```
User runs: echochamber ask "how should I refactor this?"

1. Embed query
   └── Generate embedding for question

2. Retrieve context
   ├── Vector search for similar docs/code
   └── SQLite query for relevant decisions

3. Build personality
   └── Load coding/communication style
   └── Get preference profile

4. Generate response
   ├── Build system prompt from personality
   ├── Add retrieved context
   └── Call local LLM

5. Format output
   └── Adjust verbosity/formality
   └── Inject emojis if that's your style
   └── Store interaction for learning
```

### Proxy Flow

```
AI tool sends request to localhost:3000

1. Intercept request
   └── Parse OpenAI-compatible format

2. Inject context
   ├── Get user's personality
   └── Prepend system message

3. Forward to real AI
   └── OpenAI, Claude, or Ollama

4. Return response
   └── Pass through unchanged
   └── Log for learning (optional)
```

## Security Considerations

1. **Local-First**: All data in SQLite/vector DB on your machine
2. **No Network**: By default, no external API calls
3. **Optional Sync**: Encrypted before leaving device
4. **Purge**: Single command deletes everything
5. **Export**: Full transparency via JSON/CSV export

## Performance Targets

- Codebase ingestion: ~1000 files/minute
- Query response: <2 seconds (including LLM call)
- Memory usage: <500MB for typical codebase
- Database size: ~10x original text size (with embeddings)

## Future Enhancements

- Incremental learning (only changed files)
- Background indexing
- Multi-user support (team knowledge bases)
- Web interface for browsing knowledge graph
- VS Code extension for inline suggestions
