import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { useI18n } from "@/i18n/i18n";
import type { Notify } from "./notices";
import type { Recording } from "./recording";

/** Mirrors `Sending` in src-tauri/src/obsidian.rs. */
type Sending = { status: "sent"; warning?: string } | { status: "exists"; renames: boolean };

/** Mirrors `NoteKind` in src-tauri/src/library.rs. */
export type NoteKind = "transcript" | "summary";

/** What the user must agree to before a note is written. */
export type NoteQuestion =
  | { kind: "replace"; renames: boolean }
  /** The note is no longer where it was. */
  | { kind: "missing" };

export type ObsidianNote = NonNullable<ReturnType<typeof useObsidianNote>>;

/** A note of a recording in Obsidian. `undefined` when no vault is connected. */
export function useObsidianNote(
  recording: Recording,
  kind: NoteKind,
  vault: string | null,
  onNotice: Notify,
) {
  const { t } = useI18n();
  const [isBusy, setIsBusy] = useState(false);
  const [question, setQuestion] = useState<NoteQuestion>();
  const { id } = recording;
  const note = kind === "summary" ? recording.obsidianSummary : recording.obsidian;

  async function run(action: () => Promise<void>) {
    setIsBusy(true);
    try {
      await action();
    } catch (error) {
      onNotice(String(error));
    } finally {
      setIsBusy(false);
    }
  }

  const send = (replace: boolean) =>
    void run(async () => {
      const result = await invoke<Sending>("send_to_obsidian", { id, kind, replace });
      if (result.status === "exists") setQuestion({ kind: "replace", renames: result.renames });
      else if (result.warning) onNotice(result.warning);
      else onNotice(t.recording.obsidian.saved, "success");
    });

  const open = () =>
    void run(async () => {
      if (!(await invoke<boolean>("open_in_obsidian", { id, kind }))) setQuestion({ kind: "missing" });
    });

  if (!vault) return undefined;
  return {
    isSent: note?.state === "sent" && note.vault === vault,
    isBusy,
    onSend: () => send(false),
    onOpen: open,
    question,
    /** Also after the answer, which comes in `onConfirm`. */
    onDismiss: () => setQuestion(undefined),
    // A note that was only moved back meanwhile is not replaced without asking.
    onConfirm: () => send(question?.kind === "replace"),
  };
}
