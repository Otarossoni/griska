import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

/** Mirrors `Theme` in src-tauri/src/settings.rs. */
export type Theme = Appearance | "system";

const appearances = ["obsidian", "dark", "graphite", "light"] as const;

type Appearance = (typeof appearances)[number];

/**
 * A copy of the saved theme, read before the first render. The settings come from Rust a moment
 * later, and the window would flash in the wrong colors meanwhile.
 */
const STORAGE_KEY = "griska.theme";

let current: Theme | undefined;
let stopFollowingSystem: (() => void) | undefined;

export function storedTheme(): Theme {
  const theme = localStorage.getItem(STORAGE_KEY);
  return appearances.find((appearance) => appearance === theme) ?? "system";
}

/**
 * Paints the app in `theme`. With "system", it follows the operating system as it changes,
 * between dark and light only.
 */
export function applyTheme(theme: Theme): void {
  if (theme === current) return;
  current = theme;
  localStorage.setItem(STORAGE_KEY, theme);
  stopFollowingSystem?.();
  stopFollowingSystem = undefined;
  if (theme === "system") stopFollowingSystem = followSystem(paint);
  else paint(theme);
}

function paint(appearance: Appearance): void {
  const root = document.documentElement;
  root.dataset.theme = appearance;
  // Native parts, such as scrollbars and text fields, follow too.
  root.style.colorScheme = appearance === "light" ? "light" : "dark";
}

/** Calls `onChange` now and at each change. Returns how to stop. */
function followSystem(onChange: (appearance: "dark" | "light") => void): () => void {
  const media = window.matchMedia("(prefers-color-scheme: light)");
  const fromMedia = () => onChange(media.matches ? "light" : "dark");
  if (!isTauri()) {
    fromMedia();
    media.addEventListener("change", fromMedia);
    return () => media.removeEventListener("change", fromMedia);
  }

  // The webview does not always know the system theme on Linux; Tauri asks the desktop.
  let isStopped = false;
  const appWindow = getCurrentWindow();
  void appWindow.theme().then((theme) => {
    if (isStopped) return;
    if (theme) onChange(theme);
    else fromMedia();
  });
  const unlisten = appWindow.onThemeChanged(({ payload }) => {
    if (!isStopped) onChange(payload);
  });
  return () => {
    isStopped = true;
    void unlisten.then((stop) => stop());
  };
}
