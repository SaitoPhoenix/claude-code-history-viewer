use crate::models::*;
use crate::utils::extract_project_name;
use axum::{
    extract::{Query, Path, Json},
    response::Json as ResponseJson,
    http::StatusCode,
};
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;
use chrono::{DateTime, Utc};
use uuid::Uuid;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};

// GET /api/projects/{project_path}/sessions?exclude_sidechain=...
pub async fn load_project_sessions(
    Path(project_path): Path<String>,
    Query(params): Query<HashMap<String, String>>
) -> Result<ResponseJson<ApiResponse<Vec<ClaudeSession>>>, StatusCode> {
    let exclude_sidechain = params.get("exclude_sidechain")
        .and_then(|v| v.parse::<bool>().ok())
        .unwrap_or(false);

    let start_time = std::time::Instant::now();
    let mut sessions = Vec::new();

    // Decode the project path from URL encoding
    let decoded_project_path = urlencoding::decode(&project_path)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    for entry in WalkDir::new(decoded_project_path.as_ref())
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("jsonl"))
    {
        let file_path = entry.path().to_string_lossy().to_string();
        
        let last_modified = if let Ok(metadata) = entry.metadata() {
            if let Ok(modified) = metadata.modified() {
                let dt: DateTime<Utc> = modified.into();
                dt.to_rfc3339()
            } else {
                Utc::now().to_rfc3339()
            }
        } else {
            Utc::now().to_rfc3339()
        };
        
        // Stream read file to reduce memory usage
        if let Ok(file) = std::fs::File::open(entry.path()) {
            let reader = BufReader::new(file);
            let mut messages: Vec<ClaudeMessage> = Vec::new();
            let mut session_summary: Option<String> = None;

            for (line_num, line_result) in reader.lines().enumerate() {
                if let Ok(line) = line_result {
                    if line.trim().is_empty() { continue; }

                    match serde_json::from_str::<RawLogEntry>(&line) {
                        Ok(log_entry) => {
                            if log_entry.message_type == "summary" {
                                if session_summary.is_none() { 
                                    session_summary = log_entry.summary;
                                }
                            } else {
                                if log_entry.session_id.is_none() && log_entry.timestamp.is_none() {
                                    continue;
                                }

                                let uuid = log_entry.uuid.unwrap_or_else(|| {
                                    let new_uuid = format!("{}-line-{}", Uuid::new_v4().to_string(), line_num + 1);
                                    tracing::warn!("Missing UUID in line {} of {}, generated: {}", line_num + 1, file_path, new_uuid);
                                    new_uuid
                                });
                                
                                let (role, message_id, model, stop_reason, usage) = if let Some(ref msg) = log_entry.message {
                                    (
                                        Some(msg.role.clone()),
                                        msg.id.clone(),
                                        msg.model.clone(),
                                        msg.stop_reason.clone(),
                                        msg.usage.clone()
                                    )
                                } else {
                                    (None, None, None, None, None)
                                };
                                
                                let claude_message = ClaudeMessage {
                                    uuid,
                                    parent_uuid: log_entry.parent_uuid,
                                    session_id: log_entry.session_id.unwrap_or_else(|| {
                                        tracing::warn!("Missing session_id in line {} of {}", line_num + 1, file_path);
                                        "unknown-session".to_string()
                                    }),
                                    timestamp: log_entry.timestamp.unwrap_or_else(|| {
                                        let now = Utc::now().to_rfc3339();
                                        tracing::warn!("Missing timestamp in line {} of {}, using current time: {}", line_num + 1, file_path, now);
                                        now
                                    }),
                                    message_type: log_entry.message_type,
                                    content: log_entry.message.map(|m| m.content),
                                    tool_use: log_entry.tool_use,
                                    tool_use_result: log_entry.tool_use_result,
                                    is_sidechain: log_entry.is_sidechain,
                                    usage,
                                    role,
                                    message_id,
                                    model,
                                    stop_reason,
                                };
                                messages.push(claude_message);
                            }
                        },
                        Err(e) => {
                            tracing::error!("Failed to parse JSONL at line {} in {}: {}", line_num + 1, file_path, e);
                            if line.len() > 200 {
                                tracing::error!("Line content (truncated): {}...", &line[..200]);
                            } else {
                                tracing::error!("Line content: {}", line);
                            }
                        }
                    }
                }
            }

            if !messages.is_empty() {
                // Extract actual session ID from messages
                let actual_session_id = messages.iter()
                    .find_map(|m| {
                        if m.session_id != "unknown-session" {
                            Some(m.session_id.clone())
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| "unknown-session".to_string());
                
                // Create unique session ID based on file path
                let session_id = file_path.clone();
                
                let raw_project_name = entry.path()
                    .parent()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
                    .unwrap_or("Unknown")
                    .to_string();

                let project_name = extract_project_name(&raw_project_name);

                let filtered_messages: Vec<&ClaudeMessage> = if exclude_sidechain {
                    messages.iter().filter(|m| !m.is_sidechain.unwrap_or(false)).collect()
                } else {
                    messages.iter().collect()
                };

                let message_count = filtered_messages.len();
                let first_message_time = messages[0].timestamp.clone();
                let last_message_time = messages.last().unwrap().timestamp.clone();

                let has_tool_use = messages.iter().any(|m| {
                    if m.message_type == "assistant" {
                        if let Some(content) = &m.content {
                            if let Some(content_array) = content.as_array() {
                                for item in content_array {
                                    if let Some(item_type) = item.get("type").and_then(|v| v.as_str()) {
                                        if item_type == "tool_use" {
                                            return true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    m.tool_use.is_some() || m.tool_use_result.is_some()
                });

                let has_errors = messages.iter().any(|m| {
                    if let Some(result) = &m.tool_use_result {
                        if let Some(stderr) = result.get("stderr") {
                            return !stderr.as_str().unwrap_or("").is_empty();
                        }
                    }
                    false
                });

                // Extract summary from first user message if no explicit summary
                let final_summary = if session_summary.is_none() {
                    messages.iter()
                        .find(|m| m.message_type == "user")
                        .and_then(|m| {
                            if let Some(content) = &m.content {
                                match content {
                                    serde_json::Value::String(text) => {
                                        if text.trim().is_empty() {
                                            None
                                        } else if text.chars().count() > 100 {
                                            let truncated: String = text.chars().take(100).collect();
                                            Some(format!("{}...", truncated))
                                        } else {
                                            Some(text.clone())
                                        }
                                    },
                                    serde_json::Value::Array(arr) => {
                                        for item in arr {
                                            if let Some(item_type) = item.get("type").and_then(|v| v.as_str()) {
                                                if item_type == "text" {
                                                    if let Some(text) = item.get("text").and_then(|v| v.as_str()) {
                                                        if !text.trim().is_empty() {
                                                            return if text.chars().count() > 100 {
                                                                let truncated: String = text.chars().take(100).collect();
                                                                Some(format!("{}...", truncated))
                                                            } else {
                                                                Some(text.to_string())
                                                            };
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        None
                                    },
                                    _ => None
                                }
                            } else {
                                None
                            }
                        })
                } else {
                    session_summary
                };

                sessions.push(ClaudeSession {
                    session_id,
                    actual_session_id,
                    file_path,
                    project_name,
                    message_count,
                    first_message_time,
                    last_message_time,
                    last_modified: last_modified.clone(),
                    has_tool_use,
                    has_errors,
                    summary: final_summary,
                });
            }
        }
    }

    sessions.sort_by(|a, b| b.last_modified.cmp(&a.last_modified));

    // Summary propagation logic - ensure consistent summaries for same actual_session_id
    let mut summary_map: HashMap<String, String> = HashMap::new();
    
    // First pass: collect all summaries
    for session in &sessions {
        if let Some(ref summary) = session.summary {
            if !summary.is_empty() {
                summary_map.insert(session.actual_session_id.clone(), summary.clone());
            }
        }
    }
    
    // Second pass: apply summaries to sessions that don't have them
    for session in &mut sessions {
        if session.summary.is_none() || session.summary.as_ref().map(|s| s.is_empty()).unwrap_or(false) {
            if let Some(summary) = summary_map.get(&session.actual_session_id) {
                session.summary = Some(summary.clone());
            }
        }
    }

    let elapsed = start_time.elapsed();
    tracing::debug!(
        "📊 load_project_sessions performance: {} sessions, {}ms elapsed", 
        sessions.len(), 
        elapsed.as_millis()
    );

    Ok(ResponseJson(ApiResponse::success(sessions)))
}

// GET /api/sessions/{session_path}/messages?offset=...&limit=...&exclude_sidechain=...
pub async fn load_session_messages_paginated(
    Path(session_path): Path<String>,
    Query(params): Query<HashMap<String, String>>
) -> Result<ResponseJson<ApiResponse<MessagePage>>, StatusCode> {
    let offset = params.get("offset")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    
    let limit = params.get("limit")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(20);
    
    let exclude_sidechain = params.get("exclude_sidechain")
        .and_then(|v| v.parse::<bool>().ok())
        .unwrap_or(false);

    let start_time = std::time::Instant::now();
    
    // Decode the session path from URL encoding
    let decoded_session_path = urlencoding::decode(&session_path)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    let file = std::fs::File::open(decoded_session_path.as_ref())
        .map_err(|_| StatusCode::NOT_FOUND)?;
    let reader = BufReader::new(file);
    
    // First pass: collect all messages to get total count and support reverse ordering
    let mut all_messages: Vec<ClaudeMessage> = Vec::new();
    
    for (line_num, line_result) in reader.lines().enumerate() {
        let line = line_result.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        
        if line.trim().is_empty() {
            continue;
        }
        
        match serde_json::from_str::<RawLogEntry>(&line) {
            Ok(log_entry) => {
                if log_entry.message_type != "summary" {
                    if log_entry.session_id.is_none() && log_entry.timestamp.is_none() {
                        continue;
                    }
                    
                    if exclude_sidechain && log_entry.is_sidechain.unwrap_or(false) {
                        continue;
                    }
                    
                    let (role, message_id, model, stop_reason, usage) = if let Some(ref msg) = log_entry.message {
                        (
                            Some(msg.role.clone()),
                            msg.id.clone(),
                            msg.model.clone(),
                            msg.stop_reason.clone(),
                            msg.usage.clone()
                        )
                    } else {
                        (None, None, None, None, None)
                    };
                    
                    let claude_message = ClaudeMessage {
                        uuid: log_entry.uuid.unwrap_or_else(|| format!("{}-line-{}", Uuid::new_v4().to_string(), line_num + 1)),
                        parent_uuid: log_entry.parent_uuid,
                        session_id: log_entry.session_id.unwrap_or_else(|| "unknown-session".to_string()),
                        timestamp: log_entry.timestamp.unwrap_or_else(|| Utc::now().to_rfc3339()),
                        message_type: log_entry.message_type.clone(),
                        content: log_entry.message.map(|m| m.content),
                        tool_use: log_entry.tool_use,
                        tool_use_result: log_entry.tool_use_result,
                        is_sidechain: log_entry.is_sidechain,
                        usage,
                        role,
                        message_id,
                        model,
                        stop_reason,
                    };
                    all_messages.push(claude_message);
                }
            },
            Err(e) => {
                tracing::error!("Failed to parse line {} in {}: {}. Line: {}", line_num + 1, decoded_session_path, e, line);
            }
        }
    }
    
    let total_count = all_messages.len();
    
    tracing::debug!("Pagination Debug - Total: {}, Offset: {}, Limit: {}", total_count, offset, limit);
    
    // Chat-style pagination: offset=0 means we want the newest messages (at the end)
    if total_count == 0 {
        return Ok(ResponseJson(ApiResponse::success(MessagePage {
            messages: vec![],
            total_count: 0,
            has_more: false,
            next_offset: 0,
        })));
    }
    
    // Calculate how many messages are already loaded (from newest)
    let already_loaded = offset;
    
    // Calculate remaining messages that can be loaded
    let remaining_messages = if total_count > already_loaded {
        total_count - already_loaded
    } else {
        0
    };
    
    // Actual messages to load: minimum of limit and remaining messages
    let messages_to_load = std::cmp::min(limit, remaining_messages);
    
    tracing::debug!(
        "Load calculation: total={}, already_loaded={}, remaining={}, will_load={}", 
        total_count, already_loaded, remaining_messages, messages_to_load
    );
    
    let (start_idx, end_idx) = if remaining_messages == 0 {
        (0, 0)
    } else {
        // Load from (total_count - already_loaded - messages_to_load) to (total_count - already_loaded)
        let start = total_count - already_loaded - messages_to_load;
        let end = total_count - already_loaded;
        tracing::debug!("Loading messages: start={}, end={} (will load {} messages)", start, end, messages_to_load);
        (start, end)
    };
    
    // Get the slice of messages we need
    let messages: Vec<ClaudeMessage> = all_messages
        .into_iter()
        .skip(start_idx)
        .take(end_idx - start_idx)
        .collect();
    
    // has_more is true if there are still older messages to load
    let has_more = start_idx > 0;
    let next_offset = offset + messages.len();
    
    let elapsed = start_time.elapsed();
    tracing::debug!(
        "📊 load_session_messages_paginated performance: {} messages, {}ms elapsed", 
        messages.len(), 
        elapsed.as_millis()
    );
    tracing::debug!("Result: {} messages returned, has_more={}, next_offset={}", messages.len(), has_more, next_offset);
    
    Ok(ResponseJson(ApiResponse::success(MessagePage {
        messages,
        total_count,
        has_more,
        next_offset,
    })))
}

// GET /api/sessions/{session_path}/message-count?exclude_sidechain=...
pub async fn get_session_message_count(
    Path(session_path): Path<String>,
    Query(params): Query<HashMap<String, String>>
) -> Result<ResponseJson<ApiResponse<usize>>, StatusCode> {
    let exclude_sidechain = params.get("exclude_sidechain")
        .and_then(|v| v.parse::<bool>().ok())
        .unwrap_or(false);

    // Decode the session path from URL encoding
    let decoded_session_path = urlencoding::decode(&session_path)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    let content = fs::read_to_string(decoded_session_path.as_ref())
        .map_err(|_| StatusCode::NOT_FOUND)?;

    let mut count = 0;
    
    for line in content.lines() {
        if line.trim().is_empty() {
            continue;
        }
        
        if let Ok(log_entry) = serde_json::from_str::<RawLogEntry>(line) {
            if log_entry.message_type != "summary" {
                if exclude_sidechain && log_entry.is_sidechain.unwrap_or(false) {
                    continue;
                }
                count += 1;
            }
        }
    }

    Ok(ResponseJson(ApiResponse::success(count)))
}

// POST /api/messages/search
pub async fn search_messages(
    Json(request): Json<SearchMessagesRequest>
) -> Result<ResponseJson<ApiResponse<Vec<ClaudeMessage>>>, StatusCode> {
    let projects_path = PathBuf::from(&request.claude_path).join("projects");
    let mut all_messages = Vec::new();

    if !projects_path.exists() {
        return Ok(ResponseJson(ApiResponse::success(vec![])));
    }

    for entry in WalkDir::new(&projects_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("jsonl"))
    {
        if let Ok(content) = fs::read_to_string(entry.path()) {
            for (line_num, line) in content.lines().enumerate() {
                if let Ok(log_entry) = serde_json::from_str::<RawLogEntry>(line) {
                    if log_entry.message_type == "user" || log_entry.message_type == "assistant" {
                        if let Some(message_content) = &log_entry.message {
                            let content_str = match &message_content.content {
                                serde_json::Value::String(s) => s.clone(),
                                serde_json::Value::Array(arr) => serde_json::to_string(arr).unwrap_or_default(),
                                _ => "".to_string(),
                            };

                            if content_str.to_lowercase().contains(&request.query.to_lowercase()) {
                                let claude_message = ClaudeMessage {
                                    uuid: log_entry.uuid.unwrap_or_else(|| format!("{}-line-{}", Uuid::new_v4().to_string(), line_num + 1)),
                                    parent_uuid: log_entry.parent_uuid,
                                    session_id: log_entry.session_id.unwrap_or_else(|| "unknown-session".to_string()),
                                    timestamp: log_entry.timestamp.unwrap_or_else(|| Utc::now().to_rfc3339()),
                                    message_type: log_entry.message_type,
                                    content: Some(message_content.content.clone()),
                                    tool_use: log_entry.tool_use,
                                    tool_use_result: log_entry.tool_use_result,
                                    is_sidechain: log_entry.is_sidechain,
                                    usage: message_content.usage.clone(),
                                    role: Some(message_content.role.clone()),
                                    message_id: message_content.id.clone(),
                                    model: message_content.model.clone(),
                                    stop_reason: message_content.stop_reason.clone(),
                                };
                                all_messages.push(claude_message);
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(ResponseJson(ApiResponse::success(all_messages)))
}