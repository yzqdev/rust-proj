import { setColorScheme, signal, Storage } from "nsh";

export type Appearance = "system" | "light" | "dark";

export interface Settings {
  appearance: Appearance;
  showCompleted: boolean;
  confirmRemove: boolean;
}

const SETTINGS_KEY = "settings";

const DEFAULT_SETTINGS: Settings = {
  appearance: "system",
  showCompleted: true,
  confirmRemove: true,
};

const settings = signal<Settings>({ ...DEFAULT_SETTINGS });

function isAppearance(value: unknown): value is Appearance {
  return value === "system" || value === "light" || value === "dark";
}

function parseSettings(raw: string | null): Settings {
  if (!raw) return { ...DEFAULT_SETTINGS };
  try {
    const saved = JSON.parse(raw) as Partial<Settings>;
    return {
      appearance: isAppearance(saved.appearance) ? saved.appearance : DEFAULT_SETTINGS.appearance,
      showCompleted: typeof saved.showCompleted === "boolean" ? saved.showCompleted : DEFAULT_SETTINGS.showCompleted,
      confirmRemove: typeof saved.confirmRemove === "boolean" ? saved.confirmRemove : DEFAULT_SETTINGS.confirmRemove,
    };
  } catch {
    return { ...DEFAULT_SETTINGS };
  }
}

function persist() {
  void Storage.setItem(SETTINGS_KEY, JSON.stringify(settings()));
}

function applyAppearance() {
  setColorScheme(settings().appearance);
}

export const allSettings = () => settings();

export async function loadSettings() {
  try {
    settings.set(parseSettings(await Storage.getItem(SETTINGS_KEY)));
  } catch {
    settings.set({ ...DEFAULT_SETTINGS });
  }
  applyAppearance();
}

export function setAppearance(appearance: Appearance) {
  settings.update((current) => ({ ...current, appearance }));
  applyAppearance();
  persist();
}

export function setShowCompleted(showCompleted: boolean) {
  settings.update((current) => ({ ...current, showCompleted }));
  persist();
}

export function setConfirmRemove(confirmRemove: boolean) {
  settings.update((current) => ({ ...current, confirmRemove }));
  persist();
}

export function resetSettings() {
  settings.set({ ...DEFAULT_SETTINGS });
  applyAppearance();
  persist();
}
