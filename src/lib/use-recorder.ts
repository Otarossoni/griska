import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { AudioSources } from "./use-audio-sources";
import { useTauriEvent } from "./use-tauri-event";

/** Mirrors `SourceStatus` in src-tauri/src/recorder/session.rs. */
export type SourceStatus = {
  kind: keyof AudioSources;
  deviceName: string;
  isLost: boolean;
};

/** Mirrors `RecorderState` in src-tauri/src/recorder/mod.rs. */
export type RecorderState =
  | { status: "idle" }
  | { status: "recording"; id: string; startedAtMs: number; sources: SourceStatus[] };

export type Recorder = {
  state: RecorderState;
  /** Idle and with at least one device to record. */
  canStart: boolean;
  isStopping: boolean;
  start: () => void;
  stop: () => void;
};

/** State of the recording, owned by Rust. Failures are texts for the user. */
export function useRecorder(
  { microphone, system }: AudioSources,
  onError: (message: string) => void,
): Recorder {
  const [state, setState] = useState<RecorderState>({ status: "idle" });
  const [pending, setPending] = useState<"start" | "stop">();

  useTauriEvent<RecorderState>("recorder-state", setState);
  useEffect(() => {
    if (isTauri()) void invoke<RecorderState>("get_recorder_state").then(setState);
  }, []);

  async function run(action: "start" | "stop", command: () => Promise<unknown>) {
    if (pending) return;
    setPending(action);
    try {
      await command();
    } catch (error) {
      onError(String(error));
    } finally {
      setPending(undefined);
    }
  }

  const hasDevice = microphone.selected !== undefined || system.selected !== undefined;

  return {
    state,
    canStart: state.status === "idle" && !pending && hasDevice,
    isStopping: pending === "stop",
    start: () =>
      void run("start", () =>
        invoke("start_recording", {
          microphoneId: microphone.selected?.id,
          systemId: system.selected?.id,
        }),
      ),
    stop: () => void run("stop", () => invoke("stop_recording")),
  };
}
