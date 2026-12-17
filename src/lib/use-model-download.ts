import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { useTauriEvent } from "./use-tauri-event";

/** Mirrors `ModelDownload` in src-tauri/src/transcription/mod.rs. */
export type ModelDownload = {
  status: "downloading" | "paused" | "offline";
  /** From 0 to 1. */
  progress: number;
};

/** Download of the transcription model. `null` when there is nothing being downloaded. */
export function useModelDownload(): ModelDownload | null {
  const [download, setDownload] = useState<ModelDownload | null>(null);

  useTauriEvent<ModelDownload | null>("model-download", setDownload);
  useEffect(() => {
    if (isTauri()) {
      void invoke<ModelDownload | null>("get_model_download").then(setDownload);
    }
  }, []);

  return download;
}
