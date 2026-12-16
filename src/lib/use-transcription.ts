import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { Recording } from "./recording";
import { useTauriEvent } from "./use-tauri-event";

/** Mirrors `Active` in src-tauri/src/transcription/mod.rs. */
type ActiveTranscription = {
  id: string;
  phase: "waiting" | "downloading" | "transcribing";
  progress: number;
};

/** Mirrors `Line` in src-tauri/src/transcription/transcript.rs. Times are in seconds. */
export type TranscriptLine = {
  kind: "microphone" | "system";
  start: number;
  end: number;
  text: string;
};

export type TranscriptionStatus =
  | { phase: "none" | "waiting" | "transcribing" | "done" }
  | { phase: "downloading"; progress: number };

function describeStatus(
  { id, transcription }: Recording,
  active: ActiveTranscription | null,
): TranscriptionStatus {
  if (transcription !== "pending") return { phase: transcription };
  return active?.id === id ? active : { phase: "waiting" };
}

/** Transcription of a recording. The work happens in Rust, even with the screen closed. */
export function useTranscription(recording: Recording, onError: (message: string) => void) {
  const { id, transcription } = recording;
  const [active, setActive] = useState<ActiveTranscription | null>(null);
  const [lines, setLines] = useState<TranscriptLine[]>();

  useTauriEvent<ActiveTranscription | null>("transcription-state", setActive);
  useEffect(() => {
    if (isTauri()) {
      void invoke<ActiveTranscription | null>("get_transcription_state").then(setActive);
    }
  }, []);

  useEffect(() => {
    if (transcription !== "done") return;
    let isCurrent = true;
    invoke<TranscriptLine[]>("get_transcript", { id })
      .then((next) => isCurrent && setLines(next))
      .catch((error) => isCurrent && onError(String(error)));
    return () => {
      isCurrent = false;
    };
    // `onError` changes on every render of the parent, and must not load it again.
  }, [id, transcription]);

  async function start() {
    try {
      await invoke("transcribe_recording", { id });
    } catch (error) {
      onError(String(error));
    }
  }

  return {
    status: describeStatus(recording, active),
    lines: transcription === "done" ? lines : undefined,
    start: () => void start(),
  };
}
