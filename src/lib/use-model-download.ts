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

/** `missing` when nothing is trying to download it. */
export type ModelStatus = { status: "ready" | "missing" } | ModelDownload;

/** Whether the transcription model can be used. `undefined` until known. */
export function useModelStatus(): ModelStatus | undefined {
  const download = useModelDownload();
  const [isInstalled, setIsInstalled] = useState<boolean>();
  const isDownloading = download !== null;

  useEffect(() => {
    if (!isTauri() || isDownloading) return;
    let isCurrent = true;
    void invoke<boolean>("is_model_installed").then((installed) => {
      if (isCurrent) setIsInstalled(installed);
    });
    return () => {
      isCurrent = false;
      setIsInstalled(undefined);
    };
  }, [isDownloading]);

  if (download) return download;
  if (isInstalled === undefined) return undefined;
  return { status: isInstalled ? "ready" : "missing" };
}
