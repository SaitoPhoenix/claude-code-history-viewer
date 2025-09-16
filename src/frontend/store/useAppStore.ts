import { create } from "zustand";
import * as apiService from "../services/api";
import {
  type AppState,
  type ClaudeProject,
  type ClaudeSession,
  type SearchFilters,
  type ProjectStatsSummary,
  type SessionComparison,
  type AppError,
  AppErrorType,
} from "../types";
import {
  type AnalyticsState,
  type AnalyticsViewType,
  initialAnalyticsState,
} from "../types/analytics";

// Web-only environment - no Tauri support needed

interface AppStore extends AppState {
  // Filter state
  excludeSidechain: boolean;

  // Analytics state
  analytics: AnalyticsState;

  // Actions
  initializeApp: () => Promise<void>;
  scanProjects: () => Promise<void>;
  selectProject: (project: ClaudeProject) => Promise<void>;
  selectSession: (session: ClaudeSession, pageSize?: number) => Promise<void>;
  loadMoreMessages: () => Promise<void>;
  refreshCurrentSession: () => Promise<void>;
  searchMessages: (query: string, filters?: SearchFilters) => Promise<void>;
  setSearchFilters: (filters: SearchFilters) => void;
  setError: (error: AppError | null) => void;
  setClaudePath: (path: string) => void;
  loadSessionTokenStats: (sessionPath: string) => Promise<void>;
  loadProjectTokenStats: (projectPath: string) => Promise<void>;
  loadProjectStatsSummary: (
    projectPath: string
  ) => Promise<ProjectStatsSummary>;
  loadSessionComparison: (
    sessionId: string,
    projectPath: string
  ) => Promise<SessionComparison>;
  clearTokenStats: () => void;
  setExcludeSidechain: (exclude: boolean) => void;

  // Analytics actions
  setAnalyticsCurrentView: (view: AnalyticsViewType) => void;
  setAnalyticsProjectSummary: (summary: ProjectStatsSummary | null) => void;
  setAnalyticsSessionComparison: (comparison: SessionComparison | null) => void;
  setAnalyticsLoadingProjectSummary: (loading: boolean) => void;
  setAnalyticsLoadingSessionComparison: (loading: boolean) => void;
  setAnalyticsProjectSummaryError: (error: string | null) => void;
  setAnalyticsSessionComparisonError: (error: string | null) => void;
  resetAnalytics: () => void;
  clearAnalyticsErrors: () => void;
}

const DEFAULT_PAGE_SIZE = 20; // 초기 로딩 시 20개 메시지만 로드하여 빠른 로딩

export const useAppStore = create<AppStore>((set, get) => ({
  // Initial state
  claudePath: "",
  projects: [],
  selectedProject: null,
  sessions: [],
  selectedSession: null,
  messages: [],
  pagination: {
    currentOffset: 0,
    pageSize: DEFAULT_PAGE_SIZE,
    totalCount: 0,
    hasMore: false,
    isLoadingMore: false,
  },
  searchQuery: "",
  searchResults: [],
  searchFilters: {},
  isLoading: false,
  isLoadingProjects: false,
  isLoadingSessions: false,
  isLoadingMessages: false,
  isLoadingTokenStats: false,
  error: null,
  sessionTokenStats: null,
  projectTokenStats: [],
  excludeSidechain: true,

  // Analytics state
  analytics: initialAnalyticsState,

  // Actions
  initializeApp: async () => {
    set({ isLoading: true, error: null });
    try {
      // Try to get saved path from localStorage
      const savedPath = localStorage.getItem('claudePath');
      
      if (savedPath) {
        try {
          const isValid = await apiService.validateClaudeFolder(savedPath);
          if (isValid) {
            set({ claudePath: savedPath });
            await get().scanProjects();
            return;
          }
        } catch (error) {
          console.log("Saved path validation failed:", error);
        }
      }

      // Try default path via API
      const claudePath = await apiService.getClaudeFolderPath();
      set({ claudePath });
      await get().scanProjects();
    } catch (error) {
      console.error("Failed to initialize app:", error);
      const errorMessage =
        error instanceof Error ? error.message : String(error);

      // Parse error type from message
      let errorType = AppErrorType.UNKNOWN;
      let message = errorMessage;

      if (errorMessage.includes("CLAUDE_FOLDER_NOT_FOUND:")) {
        errorType = AppErrorType.CLAUDE_FOLDER_NOT_FOUND;
        message = errorMessage.split(":")[1] || errorMessage;
      } else if (errorMessage.includes("PERMISSION_DENIED:")) {
        errorType = AppErrorType.PERMISSION_DENIED;
        message = errorMessage.split(":")[1] || errorMessage;
      }

      set({ error: { type: errorType, message } });
    } finally {
      set({ isLoading: false });
    }
  },

  scanProjects: async () => {
    const { claudePath } = get();
    if (!claudePath) return;

    set({ isLoadingProjects: true, error: null });
    try {
      const start = performance.now();
      const projects = await apiService.scanProjects(claudePath);
      
      const duration = performance.now() - start;
      if (import.meta.env.DEV) {
        console.log(
          `🚀 [Frontend] scanProjects: ${
            projects.length
          }개 프로젝트, ${duration.toFixed(1)}ms`
        );
      }

      set({ projects });
    } catch (error) {
      console.error("Failed to scan projects:", error);
      set({ error: { type: AppErrorType.UNKNOWN, message: String(error) } });
    } finally {
      set({ isLoadingProjects: false });
    }
  },

  selectProject: async (project: ClaudeProject) => {
    set({
      selectedProject: project,
      sessions: [],
      selectedSession: null,
      messages: [],
      isLoadingSessions: true,
    });
    try {
      const sessions = await apiService.loadProjectSessions(project.path, get().excludeSidechain);
      set({ sessions });
    } catch (error) {
      console.error("Failed to load project sessions:", error);
      set({ error: { type: AppErrorType.UNKNOWN, message: String(error) } });
    } finally {
      set({ isLoadingSessions: false });
    }
  },

  selectSession: async (
    session: ClaudeSession,
    pageSize = DEFAULT_PAGE_SIZE
  ) => {
    set({
      selectedSession: session,
      messages: [],
      pagination: {
        currentOffset: 0,
        pageSize,
        totalCount: 0,
        hasMore: false,
        isLoadingMore: false,
      },
      isLoadingMessages: true,
    });

    try {
      // Use file_path from session directly
      const sessionPath = session.file_path;

      // 첫 페이지 로드
      const messagePage = await apiService.loadSessionMessagesPaginated(
        sessionPath,
        0,
        pageSize,
        get().excludeSidechain
      );

      set({
        messages: messagePage.messages,
        pagination: {
          currentOffset: messagePage.next_offset,
          pageSize,
          totalCount: messagePage.total_count,
          hasMore: messagePage.has_more,
          isLoadingMore: false,
        },
        isLoadingMessages: false,
      });
    } catch (error) {
      console.error("Failed to load session messages:", error);
      set({
        error: { type: AppErrorType.UNKNOWN, message: String(error) },
        isLoadingMessages: false,
      });
    }
  },

  loadMoreMessages: async () => {
    const { selectedProject, selectedSession, pagination, messages } = get();

    if (
      !selectedProject ||
      !selectedSession ||
      !pagination.hasMore ||
      pagination.isLoadingMore
    ) {
      return;
    }

    set({
      pagination: {
        ...pagination,
        isLoadingMore: true,
      },
    });

    try {
      // Use file_path from session directly
      const sessionPath = selectedSession.file_path;

      const messagePage = await apiService.loadSessionMessagesPaginated(
        sessionPath,
        pagination.currentOffset,
        pagination.pageSize,
        get().excludeSidechain
      );

      set({
        messages: [...messagePage.messages, ...messages], // 더 오래된 메시지를 앞에 추가 (채팅 스타일)
        pagination: {
          ...pagination,
          currentOffset: messagePage.next_offset,
          hasMore: messagePage.has_more,
          isLoadingMore: false,
        },
      });
    } catch (error) {
      console.error("Failed to load more messages:", error);
      set({
        error: { type: AppErrorType.UNKNOWN, message: String(error) },
        pagination: {
          ...pagination,
          isLoadingMore: false,
        },
      });
    }
  },

  searchMessages: async (query: string, filters: SearchFilters = {}) => {
    const { claudePath } = get();
    if (!claudePath || !query.trim()) {
      set({ searchResults: [], searchQuery: "" });
      return;
    }

    set({ isLoadingMessages: true, searchQuery: query });
    try {
      const results = await apiService.searchMessages(claudePath, query, filters);
      set({ searchResults: results });
    } catch (error) {
      console.error("Failed to search messages:", error);
      set({ error: { type: AppErrorType.UNKNOWN, message: String(error) } });
    } finally {
      set({ isLoadingMessages: false });
    }
  },

  refreshCurrentSession: async () => {
    const { selectedProject, selectedSession, pagination, analytics } = get();

    if (!selectedSession) {
      console.warn("No session selected for refresh");
      return;
    }

    console.log("새로고침 시작:", selectedSession.session_id);

    // 로딩 상태 설정 (selectSession이 내부적으로 isLoadingMessages를 관리함)
    set({ error: null });

    try {
      // 프로젝트 세션 목록도 새로고침하여 message_count 업데이트
      if (selectedProject) {
        const sessions = await apiService.loadProjectSessions(selectedProject.path, get().excludeSidechain);
        set({ sessions });
      }

      // 현재 세션을 다시 로드 (첫 페이지부터)
      await get().selectSession(selectedSession, pagination.pageSize);
      
      // 분석 뷰일 때 분석 데이터도 새로고침
      if (selectedProject && (analytics.currentView === "tokenStats" || analytics.currentView === "analytics")) {
        console.log("분석 데이터 새로고침 시작:", analytics.currentView);
        
        if (analytics.currentView === "tokenStats") {
          // 토큰 통계 새로고침
          await get().loadProjectTokenStats(selectedProject.path);
          if (selectedSession?.file_path) {
            await get().loadSessionTokenStats(selectedSession.file_path);
          }
        } else if (analytics.currentView === "analytics") {
          // 분석 대시보드 새로고침
          const projectSummary = await apiService.getProjectStatsSummary(selectedProject.path);
          get().setAnalyticsProjectSummary(projectSummary);
          
          // 세션 비교 데이터도 새로고침
          if (selectedSession) {
            const sessionComparison = await apiService.getSessionComparison(
              selectedSession.actual_session_id,
              selectedProject.path
            );
            get().setAnalyticsSessionComparison(sessionComparison);
          }
        }
        
        console.log("분석 데이터 새로고침 완료");
      }
      
      console.log("새로고침 완료");
    } catch (error) {
      console.error("새로고침 실패:", error);
      set({ error: { type: AppErrorType.UNKNOWN, message: String(error) } });
    }
  },

  setSearchFilters: (filters: SearchFilters) => {
    set({ searchFilters: filters });
  },

  setError: (error: AppError | null) => {
    set({ error });
  },

  setClaudePath: async (path: string) => {
    set({ claudePath: path });

    // Save to localStorage
    try {
      localStorage.setItem('claudePath', path);
    } catch (error) {
      console.error("Failed to save claude path:", error);
    }
  },

  loadSessionTokenStats: async (sessionPath: string) => {
    try {
      set({ isLoadingTokenStats: true, error: null });
      const stats = await apiService.getSessionTokenStats(sessionPath);
      set({ sessionTokenStats: stats });
    } catch (error) {
      console.error("Failed to load session token stats:", error);
      set({
        error: {
          type: AppErrorType.UNKNOWN,
          message: `Failed to load token stats: ${error}`,
        },
        sessionTokenStats: null,
      });
    } finally {
      set({ isLoadingTokenStats: false });
    }
  },

  loadProjectTokenStats: async (projectPath: string) => {
    try {
      set({ isLoadingTokenStats: true, error: null });
      const stats = await apiService.getProjectTokenStats(projectPath);
      set({ projectTokenStats: stats });
    } catch (error) {
      console.error("Failed to load project token stats:", error);
      set({
        error: {
          type: AppErrorType.UNKNOWN,
          message: `Failed to load project token stats: ${error}`,
        },
        projectTokenStats: [],
      });
    } finally {
      set({ isLoadingTokenStats: false });
    }
  },

  loadProjectStatsSummary: async (projectPath: string) => {
    try {
      const summary = await apiService.getProjectStatsSummary(projectPath);
      return summary;
    } catch (error) {
      console.error("Failed to load project stats summary:", error);
      throw error;
    }
  },

  loadSessionComparison: async (sessionId: string, projectPath: string) => {
    try {
      const comparison = await apiService.getSessionComparison(sessionId, projectPath);
      return comparison;
    } catch (error) {
      console.error("Failed to load session comparison:", error);
      throw error;
    }
  },

  clearTokenStats: () => {
    set({ sessionTokenStats: null, projectTokenStats: [] });
  },

  setExcludeSidechain: (exclude: boolean) => {
    set({ excludeSidechain: exclude });
    // 필터 변경 시 현재 프로젝트와 세션 새로고침
    const { selectedProject, selectedSession } = get();
    if (selectedProject) {
      // 프로젝트 다시 로드하여 세션 목록의 message_count 업데이트
      get().selectProject(selectedProject);
    }
    if (selectedSession) {
      get().selectSession(selectedSession);
    }
  },

  // Analytics actions
  setAnalyticsCurrentView: (view: AnalyticsViewType) => {
    set((state) => ({
      analytics: {
        ...state.analytics,
        currentView: view,
      },
    }));
  },

  setAnalyticsProjectSummary: (summary: ProjectStatsSummary | null) => {
    set((state) => ({
      analytics: {
        ...state.analytics,
        projectSummary: summary,
      },
    }));
  },

  setAnalyticsSessionComparison: (comparison: SessionComparison | null) => {
    set((state) => ({
      analytics: {
        ...state.analytics,
        sessionComparison: comparison,
      },
    }));
  },

  setAnalyticsLoadingProjectSummary: (loading: boolean) => {
    set((state) => ({
      analytics: {
        ...state.analytics,
        isLoadingProjectSummary: loading,
      },
    }));
  },

  setAnalyticsLoadingSessionComparison: (loading: boolean) => {
    set((state) => ({
      analytics: {
        ...state.analytics,
        isLoadingSessionComparison: loading,
      },
    }));
  },

  setAnalyticsProjectSummaryError: (error: string | null) => {
    set((state) => ({
      analytics: {
        ...state.analytics,
        projectSummaryError: error,
      },
    }));
  },

  setAnalyticsSessionComparisonError: (error: string | null) => {
    set((state) => ({
      analytics: {
        ...state.analytics,
        sessionComparisonError: error,
      },
    }));
  },

  resetAnalytics: () => {
    set({ analytics: initialAnalyticsState });
  },

  clearAnalyticsErrors: () => {
    set((state) => ({
      analytics: {
        ...state.analytics,
        projectSummaryError: null,
        sessionComparisonError: null,
      },
    }));
  },
}));
