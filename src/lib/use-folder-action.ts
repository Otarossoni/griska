import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";

/** Asks for a folder or a file. Gives a text about the result, or null when none was chosen. */
export type FolderCommand =
  | "export_recordings"
  | "back_up_recordings"
  | "import_backup"
  | "save_markdown";

/**
 * Copies recordings to or from a folder that the user chooses, or saves a file there. `onNotice` receives the result,
 * which may arrive after the component is gone.
 */
export function useFolderAction(command: FolderCommand, onNotice: (message: string) => void) {
  const [isRunning, setIsRunning] = useState(false);

  async function start(args?: Record<string, unknown>) {
    setIsRunning(true);
    try {
      const report = await invoke<string | null>(command, args);
      if (report) onNotice(report);
    } catch (error) {
      onNotice(String(error));
    } finally {
      setIsRunning(false);
    }
  }

  return { isRunning, start: (args?: Record<string, unknown>) => void start(args) };
}
