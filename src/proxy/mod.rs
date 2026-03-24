use anyhow::Result;
use axum::{
    body::Body,
    extract::State,
    http::{Request, Response, StatusCode},
    routing::{any, post},
    Router,
};
use std::sync::Arc;
use tokio::net::TcpListener;

pub mod interceptor;

use interceptor::Interceptor;
use crate::memory::SqliteStore;

pub struct ProxyServer {
    port: u16,
    interceptor: Interceptor,
}

#[derive(Clone)]
struct AppState {
    interceptor: Arc<Interceptor>,
    store: Arc<SqliteStore>,
}

impl ProxyServer {
    pub async fn new(port: u16) -> Result<Self> {
        let store = SqliteStore::new().await?;
        
        Ok(Self {
            port,
            interceptor: Interceptor::new(store),
        })
    }
    
    pub async fn run(&self,
    ) -> Result<()> {
        let state = AppState {
            interceptor: Arc::new(self.interceptor.clone()),
            store: Arc::new(SqliteStore::new().await?),
        };
        
        let app = Router::new()
            .route("/health", axum::routing::get(health_check))
            .route("/v1/chat/completions", post(handle_chat_completion))
            .route("/v1/*path", any(proxy_request))
            .route("/*path", any(proxy_request))
            .with_state(state);
        
        let addr = format!("127.0.0.1:{}", self.port);
        let listener = TcpListener::bind(&addr).await?;
        
        println!("🔄 Proxy server listening on http://{}", addr);
        println!("   Configure your AI tools to use this endpoint");
        
        axum::serve(listener, app).await?;
        
        Ok(())
    }
}

async fn health_check() -> &'static str {
    "ECHOCHAMBER Proxy OK"
}

async fn handle_chat_completion(
    State(state): State<AppState>,
    req: Request<Body>,
) -> Result<Response<Body>, StatusCode> {
    // Intercept and modify the request
    let modified = state.interceptor.intercept_request(req).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    // Forward to actual AI service
    // In production, this would forward to OpenAI/Claude/Ollama
    
    let response = Response::builder()
        .status(StatusCode::OK)
        .header("content-type", "application/json")
        .body(Body::from(r#"{"choices":[{"message":{"content":"Response from your AI twin via proxy"}}]}"#))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(response)
}

async fn proxy_request(
    State(_state): State<AppState>,
    _req: Request<Body>,
) -> Result<Response<Body>, StatusCode> {
    // Pass-through for non-intercepted routes
    let response = Response::builder()
        .status(StatusCode::OK)
        .body(Body::empty())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(response)
}
