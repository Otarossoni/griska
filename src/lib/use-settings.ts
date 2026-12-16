import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { AudioFormat } from "./recording";

export type TranscriptionMode = "manual" | "automatic";

/** Mirrors `Settings` in src-tauri/src/settings.rs. */
export type Settings = {
  audioFormat: AudioFormat;
  transcription: TranscriptionMode;
};

/** Settings are saved as soon as they change. */
export function useSettings(onError: (message: string) => void) {
  const [settings, setSettings] = useState<Settings>();

  useEffect(() => {
    if (isTauri()) void invoke<Settings>("get_settings").then(setSettings);
    else setSettings({ audioFormat: "flac", transcription: "manual" });
  }, []);

  async function save(change: Partial<Settings>) {
    if (!settings) return;
    const previous = settings;
    const next = { ...settings, ...change };
    setSettings(next);
    try {
      await invoke("save_settings", { settings: next });
    } catch (error) {
      setSettings(previous);
      onError(String(error));
    }
  }

  return { settings, save: (change: Partial<Settings>) => void save(change) };
}
