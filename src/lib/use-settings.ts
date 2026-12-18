import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { syncLanguage } from "@/i18n/i18n";
import type { Language } from "@/i18n/languages";
import { type ClockChoice, syncClock } from "./clock";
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
  /** Of the interface. `null` follows the operating system. */
  language: Language | null;
  /** Of the times on the screen and in the titles of new recordings. */
  clock: ClockChoice;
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
        language: null,
        clock: "system",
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
      return;
    }
    // After saving, because Rust only then knows the language and the clock.
    if (next.language !== previous.language) await syncLanguage(next.language);
    // The language matters too, for a system that does not say its clock.
    if (next.clock !== previous.clock || next.language !== previous.language)
      await syncClock(next.clock);
  }

  return { settings, save: (change: Partial<Settings>) => void save(change) };
}
