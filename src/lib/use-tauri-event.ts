import { isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef } from "react";

/** Calls `handler` for each event sent by Rust. Does nothing in the browser. */
export function useTauriEvent<T>(name: string, handler: (payload: T) => void): void {
  const latestHandler = useRef(handler);
  useEffect(() => {
    latestHandler.current = handler;
  });

  useEffect(() => {
    if (!isTauri()) return;
    const unlisten = listen<T>(name, ({ payload }) => latestHandler.current(payload));
    return () => void unlisten.then((stop) => stop());
  }, [name]);
}
