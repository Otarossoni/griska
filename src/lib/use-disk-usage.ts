import { usePolledCommand } from "./use-polled-command";

const REFRESH_INTERVAL_MS = 30_000;

/** Mirrors `DiskUsage` in src-tauri/src/storage.rs. */
export type DiskUsage = {
  totalBytes: number;
  availableBytes: number;
};

/** Usage of the disk where recordings will be stored. */
export function useDiskUsage() {
  return usePolledCommand<DiskUsage>("get_disk_usage", REFRESH_INTERVAL_MS);
}
