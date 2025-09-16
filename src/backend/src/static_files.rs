use axum::{
    http::{header, StatusCode, Uri},
    response::{Html, IntoResponse, Json},
};

#[cfg(feature = "embed-frontend")]
use {
    mime_guess::from_path,
    rust_embed::RustEmbed,
};

#[cfg(feature = "embed-frontend")]
#[derive(RustEmbed)]
#[folder = "../../dist/"]
pub struct Assets;

#[cfg(feature = "embed-frontend")]
pub async fn static_handler(uri: Uri) -> impl IntoResponse {
    let path = uri.path().trim_start_matches('/');
    
    // If path is empty, serve index.html
    let path = if path.is_empty() { "index.html" } else { path };
    
    match Assets::get(path) {
        Some(content) => {
            let mime = from_path(path).first_or_octet_stream();
            ([(header::CONTENT_TYPE, mime.as_ref())], content.data).into_response()
        }
        None => {
            // For SPA routing, serve index.html for any non-asset path
            if !path.contains('.') && !path.starts_with("api/") {
                match Assets::get("index.html") {
                    Some(content) => {
                        let html_content = std::str::from_utf8(&content.data).unwrap_or("");
                        Html(html_content.to_string()).into_response()
                    },
                    None => (StatusCode::NOT_FOUND, "404 Not Found").into_response(),
                }
            } else {
                (StatusCode::NOT_FOUND, "404 Not Found").into_response()
            }
        }
    }
}

#[cfg(not(feature = "embed-frontend"))]
pub async fn static_handler(_uri: Uri) -> impl IntoResponse {
    // In dev mode without embedded frontend, return a helpful message
    (
        StatusCode::NOT_FOUND,
        "Frontend not embedded. Use development mode with separate frontend server.",
    )
        .into_response()
}

// Handler for catch-all routes (SPA support)
pub async fn spa_handler() -> impl IntoResponse {
    static_handler("/index.html".parse().unwrap()).await
}

// Health check endpoint that works regardless of frontend embedding
pub async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "frontend_embedded": cfg!(feature = "embed-frontend"),
        "dev_mode": cfg!(feature = "dev-mode")
    }))
}