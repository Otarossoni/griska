import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { AudioFormat } from "./recording";
import { applyTheme, storedTheme, type Theme } from "./theme";

export type TranscriptionMode = "manual" | "automatic";

/** What closing the window does while the tray icon is shown. Without the icon, it quits. */
export type CloseAction = "tray" | "quit" | "ask";

/** Mirrors `Settings` in src-tauri/src/settings.rs. */
export type Settings = {
  audioFormat: AudioFormat;
  transcription: TranscriptionMode;
  /** Shows the icon next to the clock. */
  tray: boolean;
  onClose: CloseAction;
  theme: Theme;
};

/** Settings are saved as soon as they change. */
export function useSettings(onError: (message: string) => void) {
  const [settings, setSettings] = useState<Settings>();

  useEffect(() => {
    if (isTauri()) void invoke<Settings>("get_settings").then(setSettings);
    else
      setSettings({
        audioFormat: "flac",
        transcription: "manual",
        tray: true,
        onClose: "tray",
        theme: storedTheme(),
      });
  }, []);

  async function save(change: Partial<Settings>) {
    if (!settings) return;
    const previous = settings;
    const next = { ...settings, ...change };
    setSettings(next);
    applyTheme(next.theme);
    try {
      if (isTauri()) await invoke("save_settings", { settings: next });
    } catch (error) {
      setSettings(previous);
      applyTheme(previous.theme);
      onError(String(error));
    }
  }

  return { settings, save: (change: Partial<Settings>) => void save(change) };
}
