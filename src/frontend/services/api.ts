/**
 * API Client for Claude Code History Viewer
 * Replaces Tauri commands with HTTP API calls
 */

import type {
  ClaudeProject,
  ClaudeSession,
  ClaudeMessage,
  MessagePage,
  SearchFilters,
  SessionTokenStats,
  ProjectStatsSummary,
  SessionComparison,
} from "../types";

// API Configuration
const API_BASE_URL = process.env.NODE_ENV === 'development' 
  ? 'http://localhost:3000/api' 
  : '/api';

// API Response wrapper type
interface ApiResponse<T> {
  success: boolean;
  data: T | null;
  error: string | null;
}

// HTTP client with error handling
class ApiClient {
  private baseUrl: string;

  constructor(baseUrl: string = API_BASE_URL) {
    this.baseUrl = baseUrl;
  }

  private async request<T>(
    endpoint: string,
    options: RequestInit = {}
  ): Promise<T> {
    const url = `${this.baseUrl}${endpoint}`;
    
    const config: RequestInit = {
      headers: {
        'Content-Type': 'application/json',
        ...options.headers,
      },
      ...options,
    };

    try {
      const response = await fetch(url, config);
      
      if (!response.ok) {
        throw new Error(`HTTP ${response.status}: ${response.statusText}`);
      }

      const result: ApiResponse<T> = await response.json();
      
      if (!result.success) {
        throw new Error(result.error || 'API request failed');
      }

      return result.data as T;
    } catch (error) {
      console.error(`API request failed: ${url}`, error);
      throw error;
    }
  }

  // GET request
  async get<T>(endpoint: string): Promise<T> {
    return this.request<T>(endpoint, { method: 'GET' });
  }

  // POST request  
  async post<T>(endpoint: string, data?: any): Promise<T> {
    return this.request<T>(endpoint, {
      method: 'POST',
      body: data ? JSON.stringify(data) : undefined,
    });
  }
}

// Create API client instance
const apiClient = new ApiClient();

// API Methods - Direct replacements for Tauri commands

/**
 * Get Claude folder path
 * Replaces: invoke("get_claude_folder_path")
 */
export async function getClaudeFolderPath(): Promise<string> {
  return apiClient.get<string>('/claude-folder-path');
}

/**
 * Validate Claude folder
 * Replaces: invoke("validate_claude_folder", { path })
 */
export async function validateClaudeFolder(path: string): Promise<boolean> {
  return apiClient.post<boolean>('/validate-folder', { path });
}

/**
 * Scan projects in Claude folder
 * Replaces: invoke("scan_projects", { claudePath })
 */
export async function scanProjects(claudePath: string): Promise<ClaudeProject[]> {
  const encodedPath = encodeURIComponent(claudePath);
  return apiClient.get<ClaudeProject[]>(`/projects?claude_path=${encodedPath}`);
}

/**
 * Load project sessions
 * Replaces: invoke("load_project_sessions", { projectPath, excludeSidechain })
 */
export async function loadProjectSessions(
  projectPath: string,
  excludeSidechain: boolean = true
): Promise<ClaudeSession[]> {
  const encodedPath = encodeURIComponent(projectPath);
  const params = new URLSearchParams({ exclude_sidechain: excludeSidechain.toString() });
  return apiClient.get<ClaudeSession[]>(`/projects/${encodedPath}/sessions?${params}`);
}

/**
 * Load session messages with pagination
 * Replaces: invoke("load_session_messages_paginated", { sessionPath, offset, limit, excludeSidechain })
 */
export async function loadSessionMessagesPaginated(
  sessionPath: string,
  offset: number,
  limit: number,
  excludeSidechain: boolean = true
): Promise<MessagePage> {
  const encodedPath = encodeURIComponent(sessionPath);
  const params = new URLSearchParams({
    offset: offset.toString(),
    limit: limit.toString(),
    exclude_sidechain: excludeSidechain.toString(),
  });
  return apiClient.get<MessagePage>(`/sessions/${encodedPath}/messages?${params}`);
}

/**
 * Get session message count
 * Replaces: invoke("get_session_message_count", { sessionPath })
 */
export async function getSessionMessageCount(sessionPath: string): Promise<number> {
  const encodedPath = encodeURIComponent(sessionPath);
  return apiClient.get<number>(`/sessions/${encodedPath}/message-count`);
}

/**
 * Search messages
 * Replaces: invoke("search_messages", { claudePath, query, filters })
 */
export async function searchMessages(
  claudePath: string,
  query: string,
  filters: SearchFilters = {}
): Promise<ClaudeMessage[]> {
  return apiClient.post<ClaudeMessage[]>('/messages/search', {
    claude_path: claudePath,
    query,
    filters,
  });
}

/**
 * Get session token statistics
 * Replaces: invoke("get_session_token_stats", { sessionPath })
 */
export async function getSessionTokenStats(sessionPath: string): Promise<SessionTokenStats> {
  const encodedPath = encodeURIComponent(sessionPath);
  return apiClient.get<SessionTokenStats>(`/sessions/${encodedPath}/token-stats`);
}

/**
 * Get project token statistics
 * Replaces: invoke("get_project_token_stats", { projectPath })
 */
export async function getProjectTokenStats(projectPath: string): Promise<SessionTokenStats[]> {
  const encodedPath = encodeURIComponent(projectPath);
  return apiClient.get<SessionTokenStats[]>(`/projects/${encodedPath}/token-stats`);
}

/**
 * Get project statistics summary
 * Replaces: invoke("get_project_stats_summary", { projectPath })
 */
export async function getProjectStatsSummary(projectPath: string): Promise<ProjectStatsSummary> {
  const encodedPath = encodeURIComponent(projectPath);
  return apiClient.get<ProjectStatsSummary>(`/projects/${encodedPath}/stats-summary`);
}

/**
 * Get session comparison
 * Replaces: invoke("get_session_comparison", { sessionId, projectPath })
 */
export async function getSessionComparison(
  sessionId: string,
  projectPath: string
): Promise<SessionComparison> {
  const encodedSessionId = encodeURIComponent(sessionId);
  const params = new URLSearchParams({ project_path: projectPath });
  return apiClient.get<SessionComparison>(`/sessions/${encodedSessionId}/comparison?${params}`);
}

// Health check endpoint
export async function checkApiHealth(): Promise<any> {
  return apiClient.get('/health');
}

// Export the client for custom requests if needed
export { apiClient };