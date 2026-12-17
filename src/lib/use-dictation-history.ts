import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";

/** Mirrors `DictatedText` in src-tauri/src/dictation/history.rs. */
export type DictatedText = {
  id: string;
  text: string;
  isPinned: boolean;
  updatedAt: string;
};

export type DictationHistory = {
  /** From the most to the least recent. */
  entries: DictatedText[];
  save: (id: string, text: string) => void;
  setPinned: (id: string, isPinned: boolean) => void;
  remove: (id: string) => void;
  /** Keeps the pinned ones. */
  clear: () => void;
};

/** The last dictated texts, kept on the disk by Rust, which also limits how many there are. */
export function useDictationHistory(onError: (message: string) => void): DictationHistory {
  const [entries, setEntries] = useState<DictatedText[]>([]);
  /** Commands run at the same time in Rust, so each one waits for the previous. */
  const queue = useRef(Promise.resolve());

  function run(command: string, args?: Record<string, unknown>) {
    if (!isTauri()) return;
    queue.current = queue.current.then(async () => {
      try {
        setEntries(await invoke<DictatedText[]>(command, args));
      } catch (error) {
        onError(String(error));
      }
    });
  }

  useEffect(() => run("list_dictated_texts"), []);

  return {
    entries,
    save: (id, text) => run("save_dictated_text", { id, text }),
    setPinned: (id, isPinned) => run("pin_dictated_text", { id, isPinned }),
    remove: (id) => run("delete_dictated_text", { id }),
    clear: () => run("clear_dictated_texts"),
  };
}
