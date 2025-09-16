import type { Theme } from "@/contexts/theme/context";

// Web version - use localStorage instead of Tauri store
export const saveThemeToLocalStorage = async (theme: Theme) => {
  try {
    localStorage.setItem("theme", theme);
  } catch (error) {
    console.error("Failed to save theme:", error);
  }
};

export const loadThemeFromLocalStorage = async () => {
  try {
    return localStorage.getItem("theme") as Theme | null;
  } catch (error) {
    console.error("Failed to load theme:", error);
    throw error;
  }
};
