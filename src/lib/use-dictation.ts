import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type RefObject } from "react";
import { flushSync } from "react-dom";
import { toLoudness } from "./loudness";
import type { AudioSource } from "./use-audio-sources";
import { useTauriEvent } from "./use-tauri-event";

/** Pausing takes the place of starting, so a double click would do both. */
const DOUBLE_CLICK_MS = 400;

/** How many levels are kept. At 10 per second, the last 9 seconds. */
export const LEVEL_COUNT = 90;

/** Mirrors `DictationState` in src-tauri/src/dictation/mod.rs. */
export type DictationState =
  | { status: "idle" | "finishing" }
  | { status: "listening"; sinceMs: number; recordedMs: number }
  | { status: "paused"; recordedMs: number };

export type Dictation = {
  state: DictationState;
  /** Latest levels of the microphone, from 0 to 1. Not a state: it changes 10 times per second. */
  levels: RefObject<number[]>;
  text: string;
  /** Whether the clipboard has the text as it is now. */
  isCopied: boolean;
  setText: (text: string) => void;
  start: () => void;
  pause: () => void;
  resume: () => void;
  finish: () => void;
  copy: () => void;
};

/**
 * The dictation, owned by Rust, and its text, owned by the interface because it can be edited.
 * Must be called above the screens, so that the text survives leaving one.
 */
export function useDictation(
  microphone: AudioSource,
  onError: (message: string) => void,
): Dictation {
  const [state, setState] = useState<DictationState>({ status: "idle" });
  const [text, setRenderedText] = useState("");
  const [isCopied, setIsCopied] = useState(false);
  /** Never behind, even when many events arrive before a render. */
  const latestText = useRef("");
  const levels = useRef<number[]>([]);

  function setText(next: string) {
    latestText.current = next;
    setRenderedText(next);
    setIsCopied(false);
  }

  async function run(command: string, args?: Record<string, unknown>): Promise<boolean> {
    try {
      await invoke(command, args);
      return true;
    } catch (error) {
      onError(String(error));
      return false;
    }
  }

  async function copy() {
    const copied = latestText.current;
    const isDone = await run("copy_text", { text: copied });
    if (isDone && copied === latestText.current) setIsCopied(true);
  }

  useTauriEvent<DictationState>("dictation-state", setState);
  useTauriEvent<number>("dictation-level", (peak) => {
    levels.current = [...levels.current, toLoudness(peak)].slice(-LEVEL_COUNT);
  });
  useTauriEvent<string>("dictation-text", (phrase) => {
    const current = latestText.current;
    const separator = current === "" || /\s$/.test(current) ? "" : " ";
    // At once: a key pressed before the phrase is on the screen would erase it.
    flushSync(() => setText(current + separator + phrase));
  });
  // Not when a recording or a failure ends it, to leave the clipboard alone.
  useTauriEvent("dictation-completed", () => {
    if (latestText.current.trim() !== "") void copy();
  });
  useEffect(() => {
    if (isTauri()) void invoke<DictationState>("get_dictation_state").then(setState);
  }, []);

  return {
    state,
    levels,
    text,
    isCopied,
    setText,
    start: () => {
      if (microphone.selected) {
        levels.current = [];
        void run("start_dictation", { microphoneId: microphone.selected.id });
      }
    },
    pause: () => {
      const isDoubleClick =
        state.status === "listening" && Date.now() - state.sinceMs < DOUBLE_CLICK_MS;
      if (!isDoubleClick) void run("pause_dictation");
    },
    resume: () => void run("resume_dictation"),
    finish: () => void run("finish_dictation"),
    copy: () => void copy(),
  };
}
