import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import type { Recording } from "./recording";
import { useTauriEvent } from "./use-tauri-event";

/**
 * Finished recordings, newest first. Reads them again when one is opened, because its files
 * may have been damaged outside the app.
 */
export function useRecordings(openId: string | undefined) {
  const [recordings, setRecordings] = useState<Recording[]>();

  const latestRequest = useRef(0);

  async function refresh() {
    const request = ++latestRequest.current;
    const all = isTauri() ? await invoke<Recording[]>("list_recordings") : [];
    // Replies may arrive out of order, and an old one must not win.
    if (request !== latestRequest.current) return;
    setRecordings(all.filter(({ state }) => state !== "recording"));
  }

  useTauriEvent("library-changed", () => void refresh());
  useEffect(() => void refresh(), [openId]);

  return { recordings: recordings ?? [], isLoading: recordings === undefined };
}
