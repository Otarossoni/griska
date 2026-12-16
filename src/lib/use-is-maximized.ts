import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";

/** Tracks whether the app window is maximized. Always false in the browser. */
export function useIsMaximized(): boolean {
  const [isMaximized, setIsMaximized] = useState(false);

  useEffect(() => {
    if (!isTauri()) return;

    const appWindow = getCurrentWindow();
    let isActive = true;
    const update = async () => {
      const maximized = await appWindow.isMaximized();
      if (isActive) setIsMaximized(maximized);
    };

    void update();
    const unlisten = appWindow.onResized(() => void update());

    return () => {
      isActive = false;
      void unlisten.then((stop) => stop());
    };
  }, []);

  return isMaximized;
}
