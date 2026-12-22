import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import type { Notify } from "./notices";

/** Asks for a folder or a file. Gives a report, or null when none was chosen. */
export type FolderCommand =
  | "export_recordings"
  | "back_up_recordings"
  | "import_backup"
  | "save_transcript"
  | "save_summary";

/** What Rust says about a copy. */
type Report = { message: string; isComplete: boolean };

/**
 * Copies recordings to or from a folder that the user chooses, or saves a file there. `onNotice` receives the result,
 * which may arrive after the component is gone.
 */
export function useFolderAction(command: FolderCommand, onNotice: Notify) {
  const [isRunning, setIsRunning] = useState(false);

  async function start(args?: Record<string, unknown>) {
    setIsRunning(true);
    try {
      const report = await invoke<Report | null>(command, args);
      if (report) onNotice(report.message, report.isComplete ? "success" : "problem");
    } catch (error) {
      onNotice(String(error));
    } finally {
      setIsRunning(false);
    }
  }

  return { isRunning, start: (args?: Record<string, unknown>) => void start(args) };
}
