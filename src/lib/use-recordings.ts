import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { Recording } from "./recording";
import { useTauriEvent } from "./use-tauri-event";

/** Finished recordings, newest first. */
export function useRecordings() {
  const [recordings, setRecordings] = useState<Recording[]>();

  async function refresh() {
    const all = isTauri() ? await invoke<Recording[]>("list_recordings") : [];
    setRecordings(all.filter(({ state }) => state !== "recording"));
  }

  useTauriEvent("library-changed", () => void refresh());
  useEffect(() => void refresh(), []);

  return { recordings: recordings ?? [], isLoading: recordings === undefined };
}
