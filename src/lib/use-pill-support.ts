import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

/** Whether this desktop can keep the pill in a corner. `undefined` while loading. */
export function usePillSupport(): boolean | undefined {
  const [isSupported, setIsSupported] = useState<boolean>();

  useEffect(() => {
    if (isTauri()) void invoke<boolean>("is_pill_supported").then(setIsSupported);
    else setIsSupported(true);
  }, []);

  return isSupported;
}
