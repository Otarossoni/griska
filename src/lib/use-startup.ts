import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

/**
 * Whether the system opens the app at login. The system keeps it, not the settings of the app,
 * because the user can also change it there.
 */
export function useStartup(onError: (message: string) => void) {
  /** `undefined` while loading, and `null` where it cannot be changed, as during development. */
  const [startup, setStartup] = useState<boolean | null>();

  useEffect(() => {
    if (isTauri()) void invoke<boolean | null>("get_startup").then(setStartup);
    else setStartup(null);
  }, []);

  async function change(enabled: boolean) {
    setStartup(enabled);
    try {
      await invoke("set_startup", { enabled });
    } catch (error) {
      setStartup(!enabled);
      onError(String(error));
    }
  }

  return { startup, setStartup: (enabled: boolean) => void change(enabled) };
}
