import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";

/**
 * Result of a Rust command, refreshed periodically and whenever the window regains
 * focus or Rust sends `event`. `undefined` while loading; `null` on failure and in the browser.
 */
export function usePolledCommand<T>(
  command: string,
  intervalMs: number,
  event?: string,
): T | null | undefined {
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
        if (!isActive) return;
        // Each answer is a new object. Keeping an equal one spares a render of the whole app.
        setResult((previous) =>
          JSON.stringify(previous) === JSON.stringify(next) ? previous : next,
        );
      } catch (error) {
        console.error(`Command "${command}" failed`, error);
        if (isActive) setResult(null);
      }
    };

    const handleFocus = () => void refresh();
    void refresh();
    const interval = setInterval(() => void refresh(), intervalMs);
    window.addEventListener("focus", handleFocus);
    const unlisten = event === undefined ? undefined : listen(event, () => void refresh());

    return () => {
      isActive = false;
      clearInterval(interval);
      window.removeEventListener("focus", handleFocus);
      void unlisten?.then((stop) => stop());
    };
  }, [command, intervalMs, event]);

  return result;
}
