use axum::{
    http::Method,
    response::Json,
    routing::{get, post},
    Router,
};
use serde_json::{json, Value};
use tower::ServiceBuilder;
use tower_http::cors::{Any, CorsLayer};
use tracing::info;
use tracing_subscriber;

mod models;
mod utils;
mod handlers;
mod static_files;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    let app = create_app();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    info!("Claude Code History Viewer backend starting on port 3000");

    axum::serve(listener, app).await.unwrap();
}

fn create_app() -> Router {
    // Configure CORS - more restrictive when frontend is embedded
    let cors = if cfg!(feature = "embed-frontend") {
        // Same-origin only when embedded
        CorsLayer::new()
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
            .allow_headers(Any)
    } else {
        // Allow any origin in dev mode for separate frontend
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
            .allow_headers(Any)
    };

    let mut app = Router::new()
        // Health check endpoint with frontend info
        .route("/health", get(static_files::health_check))
        
        // API routes
        .route("/api/health", get(api_health))
        
        // Project management endpoints
        .route("/api/claude-folder-path", get(handlers::project::get_claude_folder_path))
        .route("/api/validate-folder", post(handlers::project::validate_claude_folder))
        .route("/api/projects", get(handlers::project::scan_projects))
        
        // Session management endpoints
        .route("/api/projects/:project_path/sessions", get(handlers::session::load_project_sessions))
        .route("/api/sessions/:session_path/messages", get(handlers::session::load_session_messages_paginated))
        .route("/api/sessions/:session_path/message-count", get(handlers::session::get_session_message_count))
        .route("/api/messages/search", post(handlers::session::search_messages))
        
        // Statistics endpoints
        .route("/api/sessions/:session_path/token-stats", get(handlers::stats::get_session_token_stats))
        .route("/api/projects/:project_path/token-stats", get(handlers::stats::get_project_token_stats))
        .route("/api/projects/:project_path/stats-summary", get(handlers::stats::get_project_stats_summary))
        .route("/api/sessions/:session_id/comparison", get(handlers::stats::get_session_comparison));

    // Add static file serving when frontend is embedded
    #[cfg(feature = "embed-frontend")]
    {
        app = app
            // Serve static assets
            .route("/assets/*path", get(static_files::static_handler))
            // Catch-all for SPA routing (must be last)
            .fallback(static_files::spa_handler);
    }

    app.layer(
        ServiceBuilder::new()
            .layer(cors)
            .into_inner(),
    )
}

// Health check handler
async fn health_check() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "claude-code-history-viewer-backend",
        "version": "1.0.0-beta.4"
    }))
}

// API health check handler
async fn api_health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "message": "Claude Code History Viewer API is running",
        "endpoints": {
            "projects": "GET /api/projects",
            "sessions": "GET /api/projects/:path/sessions",
            "messages": "GET /api/sessions/:path/messages",
            "token-stats": "GET /api/sessions/:path/token-stats",
            "project-stats": "GET /api/projects/:path/stats-summary"
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_health_endpoint() {
        let app = create_app();

        let response = app
            .oneshot(
                axum::http::Request::builder()
                    .uri("/health")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_api_health_endpoint() {
        let app = create_app();

        let response = app
            .oneshot(
                axum::http::Request::builder()
                    .uri("/api/health")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }
}