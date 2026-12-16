import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { AudioFormat } from "./recording";

/** Mirrors `Settings` in src-tauri/src/settings.rs. */
export type Settings = {
  audioFormat: AudioFormat;
};

/** Settings are saved as soon as they change. */
export function useSettings(onError: (message: string) => void) {
  const [settings, setSettings] = useState<Settings>();

  useEffect(() => {
    if (isTauri()) void invoke<Settings>("get_settings").then(setSettings);
    else setSettings({ audioFormat: "flac" });
  }, []);

  async function save(next: Settings) {
    const previous = settings;
    setSettings(next);
    try {
      await invoke("save_settings", { settings: next });
    } catch (error) {
      setSettings(previous);
      onError(String(error));
    }
  }

  return { settings, save };
}
