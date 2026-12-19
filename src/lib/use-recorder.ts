import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type RefObject } from "react";
import { DOUBLE_CLICK_MS } from "./double-click";
import { addPeak } from "./loudness";
import { requestedDevices, type AudioSources } from "./use-audio-sources";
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

/** Mirrors `Levels` in src-tauri/src/recorder/session.rs. */
export type SourcePeaks = Record<keyof AudioSources, number | null>;

/** Latest levels of each source, from 0 to 1. */
export type SourceLevels = Record<keyof AudioSources, number[]>;

const NO_LEVELS: SourceLevels = { microphone: [], system: [] };

export type Recorder = {
  state: RecorderState;
  /** Idle and with at least one device to record. */
  canStart: boolean;
  isStopping: boolean;
  /** Not a state: it changes 10 times per second. */
  levels: RefObject<SourceLevels>;
  start: () => void;
  /** Stops at once or, if the user chose so, asks first. */
  stop: () => void;
  /** The recording goes on while it is open. */
  stopQuestion: { isOpen: boolean; confirm: () => void; cancel: () => void };
};

/** State of the recording, owned by Rust. Failures are texts for the user. */
export function useRecorder(
  audioSources: AudioSources,
  mustConfirmStop: boolean,
  onError: (message: string) => void,
): Recorder {
  const [state, setState] = useState<RecorderState>({ status: "idle" });
  const [pending, setPending] = useState<"start" | "stop">();

  const [isAskingToStop, setIsAskingToStop] = useState(false);
  const levels = useRef(NO_LEVELS);

  useTauriEvent<RecorderState>("recorder-state", (next) => {
    if (next.status === "idle") {
      levels.current = NO_LEVELS;
      // It may have ended by itself, and the question must not come back in the next one.
      setIsAskingToStop(false);
    }
    setState(next);
  });
  // From the tray.
  useTauriEvent("stop-requested", askToStop);
  useTauriEvent<SourcePeaks>("recorder-levels", (peaks) => {
    levels.current = {
      microphone: addPeak(levels.current.microphone, peaks.microphone ?? 0),
      system: addPeak(levels.current.system, peaks.system ?? 0),
    };
  });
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

  function askToStop() {
    if (state.status === "recording" && !pending) setIsAskingToStop(true);
  }

  const stopNow = () => void run("stop", () => invoke("stop_recording"));

  const devices = requestedDevices(audioSources);
  const hasDevice = devices.microphoneId !== undefined || devices.systemId !== undefined;

  return {
    state,
    canStart: state.status === "idle" && !pending && hasDevice,
    isStopping: pending === "stop",
    levels,
    start: () => void run("start", () => invoke("start_recording", devices)),
    stop: () => {
      const isDoubleClick =
        state.status === "recording" && Date.now() - state.startedAtMs < DOUBLE_CLICK_MS;
      if (isDoubleClick) return;
      if (mustConfirmStop) askToStop();
      else stopNow();
    },
    stopQuestion: {
      isOpen: isAskingToStop,
      confirm: stopNow,
      cancel: () => setIsAskingToStop(false),
    },
  };
}
