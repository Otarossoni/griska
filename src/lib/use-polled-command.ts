import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

/**
 * Result of a Rust command, refreshed periodically and whenever the window regains
 * focus. `undefined` while loading; `null` on failure and in the browser.
 */
export function usePolledCommand<T>(command: string, intervalMs: number): T | null | undefined {
  const [result, setResult] = useState<T | null>();

  useEffect(() => {
    if (!isTauri()) {
      setResult(null);
      return;
    }

    let isActive = true;
    const refresh = async () => {
      try {
        const next = await invoke<T>(command);
        if (isActive) setResult(next);
      } catch (error) {
        console.error(`Command "${command}" failed`, error);
        if (isActive) setResult(null);
      }
    };

    const handleFocus = () => void refresh();
    void refresh();
    const interval = setInterval(() => void refresh(), intervalMs);
    window.addEventListener("focus", handleFocus);

    return () => {
      isActive = false;
      clearInterval(interval);
      window.removeEventListener("focus", handleFocus);
    };
  }, [command, intervalMs]);

  return result;
}
