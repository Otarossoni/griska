import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type RefObject } from "react";
import { DOUBLE_CLICK_MS } from "./double-click";
import type { AudioFormat } from "./recording";
import { addPeak } from "./loudness";
import { requestedDevices, type AudioSources } from "./use-audio-sources";
import { useTauriEvent } from "./use-tauri-event";

/** Mirrors `SourceStatus` in src-tauri/src/recorder/session.rs. */
export type SourceStatus = {
  kind: keyof AudioSources;
  deviceName: string;
  isLost: boolean;
  /** Turned off by the user. Its track goes on in silence. */
  isMuted: boolean;
};

/** Mirrors `RecorderState` in src-tauri/src/recorder/mod.rs. */
export type RecorderState =
  | { status: "idle" }
  | {
      status: "recording";
      id: string;
      title: string;
      startedAtMs: number;
      /** Time recorded until `sinceMs` or, while paused, in total. */
      recordedMs: number;
      /** `null` while paused. */
      sinceMs: number | null;
      sources: SourceStatus[];
      /** Final format. Until the end, the tracks are WAV. */
      format: AudioFormat;
      /** How fast the files grow while recording. */
      bytesPerSecond: number;
    };

export type ActiveRecording = Extract<RecorderState, { status: "recording" }>;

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
  /** Being stopped or discarded, so nothing else can be asked of it. */
  isEnding: boolean;
  /** Not a state: it changes 10 times per second. */
  levels: RefObject<SourceLevels>;
  start: () => void;
  /** Stops at once or, if the user chose so, asks first. */
  stop: () => void;
  /** The recording goes on while it is open. */
  stopQuestion: Question;
  pause: () => void;
  resume: () => void;
  /** Turns a source of the recording off or on again. */
  setMuted: (kind: keyof AudioSources, muted: boolean) => void;
  /** Names the recording in progress. */
  rename: (title: string) => void;
  /** Always asks first. */
  discard: () => void;
  discardQuestion: Question;
};

type Question = { isOpen: boolean; confirm: () => void; cancel: () => void };

/** A recording that has just been saved, however it ended. */
export type SavedRecording = {
  id: string;
  title: string;
  /** Whether the user stopped it in this window. */
  wasStoppedHere: boolean;
};
type Ending = "stop" | "discard";

/** State of the recording, owned by Rust. Failures are texts for the user. */
export function useRecorder(
  audioSources: AudioSources,
  mustConfirmStop: boolean,
  onError: (message: string) => void,
  onSaved: (saved: SavedRecording) => void,
): Recorder {
  const [state, setState] = useState<RecorderState>({ status: "idle" });
  const [pending, setPending] = useState<"start" | Ending>();
  /** What is waiting for an answer. */
  const [asked, setAsked] = useState<Ending>();
  const levels = useRef(NO_LEVELS);
  /** Of the last recording, which is idle by the time it is saved. */
  const last = useRef({ id: "", title: "" });
  const wasStoppedHere = useRef(false);
  /**
   * Requests not answered yet. Rust runs commands at the same time, and a name typed just before
   * stopping would be lost if the stop arrived first.
   */
  const requests = useRef<Promise<unknown>>(Promise.resolve());

  function follow(next: RecorderState) {
    if (next.status !== "recording") return;
    if (next.id !== last.current.id) wasStoppedHere.current = false;
    last.current = { id: next.id, title: next.title };
  }

  useTauriEvent<RecorderState>("recorder-state", (next) => {
    if (next.status === "idle") {
      levels.current = NO_LEVELS;
      // It may have ended by itself, and the question must not come back in the next one.
      setAsked(undefined);
    }
    follow(next);
    setState(next);
  });
  // Not when it was discarded.
  useTauriEvent<[id: string, seconds: number]>("recording-saved", ([id]) => {
    const title = id === last.current.id ? last.current.title : "";
    onSaved({ id, title, wasStoppedHere: wasStoppedHere.current });
    wasStoppedHere.current = false;
  });
  // From the tray.
  useTauriEvent("stop-requested", () => ask("stop"));
  useTauriEvent<SourcePeaks>("recorder-levels", (peaks) => {
    levels.current = {
      microphone: addPeak(levels.current.microphone, peaks.microphone ?? 0),
      system: addPeak(levels.current.system, peaks.system ?? 0),
    };
  });
  useEffect(() => {
    if (!isTauri()) return;
    void invoke<RecorderState>("get_recorder_state").then((next) => {
      follow(next);
      setState(next);
    });
  }, []);

  async function run(action: "start" | Ending, command: () => Promise<unknown>) {
    if (pending) return;
    setPending(action);
    try {
      await requests.current;
      await command();
    } catch (error) {
      onError(String(error));
    } finally {
      setPending(undefined);
    }
  }

  function ask(ending: Ending) {
    if (state.status === "recording" && !pending) setAsked(ending);
  }

  const stopNow = () =>
    void run("stop", () => {
      wasStoppedHere.current = true;
      return invoke("stop_recording");
    });
  const discardNow = () => void run("discard", () => invoke("discard_recording"));
  /** The new state arrives as an event. */
  function request(command: string, args?: Record<string, unknown>) {
    const answer = invoke(command, args).catch((error: unknown) => onError(String(error)));
    requests.current = Promise.all([requests.current, answer]);
  }
  const question = (ending: Ending, confirm: () => void): Question => ({
    isOpen: asked === ending,
    confirm,
    cancel: () => setAsked(undefined),
  });

  const devices = requestedDevices(audioSources);
  const hasDevice = devices.microphoneId !== undefined || devices.systemId !== undefined;

  return {
    state,
    canStart: state.status === "idle" && !pending && hasDevice,
    isStopping: pending === "stop",
    isEnding: pending === "stop" || pending === "discard",
    levels,
    start: () => void run("start", () => invoke("start_recording", devices)),
    stop: () => {
      const isDoubleClick =
        state.status === "recording" && Date.now() - state.startedAtMs < DOUBLE_CLICK_MS;
      if (isDoubleClick) return;
      if (mustConfirmStop) ask("stop");
      else stopNow();
    },
    stopQuestion: question("stop", stopNow),
    pause: () => request("pause_recording"),
    resume: () => request("resume_recording"),
    setMuted: (kind, muted) => request("mute_source", { kind, muted }),
    rename: (title) => request("name_recording", { title }),
    discard: () => ask("discard"),
    discardQuestion: question("discard", discardNow),
  };
}
