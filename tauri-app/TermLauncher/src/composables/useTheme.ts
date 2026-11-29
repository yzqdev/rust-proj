import { ref } from "vue";

export type ThemeMode = "light" | "dark";

const STORAGE_KEY = "termlauncher-theme";
const mode = ref<ThemeMode>("light");

export function applyTheme(next: ThemeMode) {
  mode.value = next;
  document.documentElement.classList.toggle("dark", next === "dark");
  document.documentElement.style.colorScheme = next;
  localStorage.setItem(STORAGE_KEY, next);
}

export function initTheme() {
  const stored = localStorage.getItem(STORAGE_KEY);
  if (stored === "light" || stored === "dark") {
    applyTheme(stored);
    return;
  }

  const prefersDark = window.matchMedia?.(
    "(prefers-color-scheme: dark)",
  ).matches;
  applyTheme(prefersDark ? "dark" : "light");
}

export function useTheme() {
  return {
    mode,
    toggle: () => applyTheme(mode.value === "dark" ? "light" : "dark"),
  };
}
