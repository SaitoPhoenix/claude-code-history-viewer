use crate::models::*;
use crate::utils::{extract_project_name, estimate_message_count_from_size};
use axum::{
    extract::{Query, Json},
    response::Json as ResponseJson,
    http::StatusCode,
};
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;
use chrono::{DateTime, Utc};
use std::collections::HashMap;

// GET /api/claude-folder-path
pub async fn get_claude_folder_path() -> Result<ResponseJson<ApiResponse<String>>, StatusCode> {
    let home_dir = dirs::home_dir()
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    let claude_path = home_dir.join(".claude");

    if !claude_path.exists() {
        return Ok(ResponseJson(ApiResponse::error(format!(
            "CLAUDE_FOLDER_NOT_FOUND:Claude folder not found at {}",
            claude_path.display()
        ))));
    }

    if fs::read_dir(&claude_path).is_err() {
        return Ok(ResponseJson(ApiResponse::error(
            "PERMISSION_DENIED:Cannot access Claude folder. Please check permissions.".to_string()
        )));
    }

    Ok(ResponseJson(ApiResponse::success(claude_path.to_string_lossy().to_string())))
}

// POST /api/validate-folder
pub async fn validate_claude_folder(
    Json(request): Json<ValidateFolderRequest>
) -> Result<ResponseJson<ApiResponse<bool>>, StatusCode> {
    let path_buf = PathBuf::from(&request.path);

    if !path_buf.exists() {
        return Ok(ResponseJson(ApiResponse::success(false)));
    }

    if path_buf.file_name().and_then(|n| n.to_str()) == Some(".claude") {
        let projects_path = path_buf.join("projects");
        return Ok(ResponseJson(ApiResponse::success(
            projects_path.exists() && projects_path.is_dir()
        )));
    }

    let claude_path = path_buf.join(".claude");
    if claude_path.exists() && claude_path.is_dir() {
        let projects_path = claude_path.join("projects");
        return Ok(ResponseJson(ApiResponse::success(
            projects_path.exists() && projects_path.is_dir()
        )));
    }

    Ok(ResponseJson(ApiResponse::success(false)))
}

// GET /api/projects?claude_path=...
pub async fn scan_projects(
    Query(params): Query<HashMap<String, String>>
) -> Result<ResponseJson<ApiResponse<Vec<ClaudeProject>>>, StatusCode> {
    let claude_path = params.get("claude_path")
        .ok_or(StatusCode::BAD_REQUEST)?;

    let start_time = std::time::Instant::now();
    let projects_path = PathBuf::from(claude_path).join("projects");

    if !projects_path.exists() {
        return Ok(ResponseJson(ApiResponse::success(vec![])));
    }

    let mut projects = Vec::new();

    for entry in WalkDir::new(&projects_path)
        .min_depth(1)
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_dir())
    {
        let raw_project_name = entry.file_name().to_string_lossy().to_string();
        let project_path = entry.path().to_string_lossy().to_string();
        let project_name = extract_project_name(&raw_project_name);

        let mut session_count = 0;
        let mut message_count = 0;
        let mut last_modified = None;

        for jsonl_entry in WalkDir::new(entry.path())
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("jsonl"))
        {
            session_count += 1;

            if let Ok(metadata) = jsonl_entry.metadata() {
                if let Ok(modified) = metadata.modified() {
                    if last_modified.is_none() || modified > last_modified.unwrap() {
                        last_modified = Some(modified);
                    }
                }
                
                // Estimate message count from file size - much faster
                let estimated_messages = estimate_message_count_from_size(metadata.len());
                message_count += estimated_messages;
            }
        }

        let last_modified_str = last_modified
            .map(|lm| {
                let dt: DateTime<Utc> = lm.into();
                dt.to_rfc3339()
            })
            .unwrap_or_else(|| Utc::now().to_rfc3339());

        projects.push(ClaudeProject {
            name: project_name,
            path: project_path,
            session_count,
            message_count,
            last_modified: last_modified_str,
        });
    }

    projects.sort_by(|a, b| b.last_modified.cmp(&a.last_modified));

    let elapsed = start_time.elapsed();
    tracing::debug!(
        "📊 scan_projects performance: {} projects, {}ms elapsed", 
        projects.len(), 
        elapsed.as_millis()
    );

    Ok(ResponseJson(ApiResponse::success(projects)))
}