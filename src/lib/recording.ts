import { getMessages } from "@/i18n/i18n";
import type { AudioSources } from "./use-audio-sources";

export type AudioFormat = "flac" | "wav";

/** Mirrors `RecordingSummary` in src-tauri/src/library.rs. */
export type Recording = {
  id: string;
  title: string;
  /** ISO 8601 date and time. */
  recordedAt: string;
  durationSeconds: number;
  sizeBytes: number;
  format: AudioFormat;
  state: "recording" | "converting" | "ready" | "failed";
  /** Whether the app closed unexpectedly while recording. */
  recovered: boolean;
  tracks: { kind: keyof AudioSources; deviceName: string }[];
  /** In the language of the interface. */
  warnings: string[];
  /** Normalized amplitudes, from 0 to 1. */
  waveform: number[];
  /** `pending` from the request to the end of the transcription. */
  transcription: "none" | "pending" | "done";
  /** The note of the transcript in Obsidian. */
  obsidian?: SentNote | null;
  /** The note of the summary. */
  obsidianSummary?: SentNote | null;
};

/** `pending` when it could not be sent yet. */
type SentNote = { state: "pending" } | { state: "sent"; vault: string; note: string };

const coverTones = [
  "blue",
  "green",
  "amber",
  "violet",
  "pink",
  "coral",
  "indigo",
  "teal",
] as const;
export type CoverTone = (typeof coverTones)[number];

/** Cover color of a recording. Derived from the id, so that it never changes. */
export function recordingTone(id: string): CoverTone {
  const sum = [...id].reduce((total, character) => total + character.charCodeAt(0), 0);
  return coverTones[sum % coverTones.length] ?? "blue";
}

/** Short label for recordings that need attention. */
export function recordingBadge({ state, recovered }: Recording): string | undefined {
  const { badges } = getMessages().recordings;
  if (state === "failed") return badges.failed;
  if (state === "converting") return badges.converting;
  return recovered ? badges.recovered : undefined;
}
