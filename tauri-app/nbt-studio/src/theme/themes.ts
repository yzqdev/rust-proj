// Four icon themes, mirroring the C# version's icon sets (tryashtar / amber
// are the original theme names; mono and forest extend the set). Each theme
// supplies CSS variables that color the tree node icons.

export interface IconTheme {
  id: string;
  label: string;
  vars: Record<string, string>;
}

export const ICON_THEMES: IconTheme[] = [
  {
    id: "tryashtar",
    label: "Tryashtar",
    vars: {
      "--icon-color": "#409eff",
      "--icon-scalar": "#67c23a",
      "--icon-string": "#e6a23c",
      "--icon-array": "#909399",
      "--icon-container": "#409eff",
    },
  },
  {
    id: "amber",
    label: "Amber",
    vars: {
      "--icon-color": "#d97706",
      "--icon-scalar": "#f59e0b",
      "--icon-string": "#fbbf24",
      "--icon-array": "#b45309",
      "--icon-container": "#92400e",
    },
  },
  {
    id: "mono",
    label: "Mono",
    vars: {
      "--icon-color": "#6b7280",
      "--icon-scalar": "#374151",
      "--icon-string": "#9ca3af",
      "--icon-array": "#4b5563",
      "--icon-container": "#111827",
    },
  },
  {
    id: "forest",
    label: "Forest",
    vars: {
      "--icon-color": "#16a34a",
      "--icon-scalar": "#22c55e",
      "--icon-string": "#84cc16",
      "--icon-array": "#15803d",
      "--icon-container": "#065f46",
    },
  },
];

const STORAGE_KEY = "nbtstudio.iconTheme";

function applyVars(vars: Record<string, string>): void {
  for (const [k, v] of Object.entries(vars)) {
    document.documentElement.style.setProperty(k, v);
  }
}

/** Applies a theme by id and remembers it; returns the applied id. */
export function applyTheme(id: string): string {
  const theme = ICON_THEMES.find((t) => t.id === id) ?? ICON_THEMES[0];
  applyVars(theme.vars);
  try {
    localStorage.setItem(STORAGE_KEY, theme.id);
  } catch {
    // storage may be unavailable; theme still applies for this session
  }
  return theme.id;
}

/** Restores the saved theme (call once at startup). Returns the applied id. */
export function restoreTheme(): string {
  let saved = "";
  try {
    saved = localStorage.getItem(STORAGE_KEY) ?? "";
  } catch {
    saved = "";
  }
  return applyTheme(saved);
}
