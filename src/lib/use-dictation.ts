import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type RefObject } from "react";
import { flushSync } from "react-dom";
import { DOUBLE_CLICK_MS } from "./double-click";
import { addPeak } from "./loudness";
import type { AudioSource } from "./use-audio-sources";
import { useDictationHistory, type DictatedText } from "./use-dictation-history";
import { useTauriEvent } from "./use-tauri-event";

/**
 * How long after the last typed change the text goes to the history. A phrase from Rust, or the
 * window losing the focus, saves it at once: quitting from the tray takes the focus first.
 */
const SAVE_DELAY_MS = 500;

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
  /** Empties the screen. The text stays in the history. */
  clear: () => void;
  /** Starts a new text. */
  start: () => void;
  /** Starts adding to the text on the screen. */
  continueText: () => void;
  pause: () => void;
  resume: () => void;
  finish: () => void;
  copy: () => void;
  history: {
    /** Without the text on the screen, unless it was opened from here. */
    entries: DictatedText[];
    /** Entry of the text on the screen, if it has one. */
    openId: string | undefined;
    /** Returns whether it was copied. */
    copy: (entry: DictatedText) => Promise<boolean>;
    /** Shows an entry on the screen. Not for use during a dictation. */
    open: (entry: DictatedText) => void;
    setPinned: (id: string, isPinned: boolean) => void;
    remove: (id: string) => void;
    /** Keeps the pinned ones. */
    clear: () => void;
  };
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
  const [copiedText, setCopiedText] = useState<string>();
  const [openId, setRenderedOpenId] = useState<string>();
  const history = useDictationHistory(onError);
  /** Never behind, even when many events arrive before a render. */
  const latestText = useRef("");
  const latestOpenId = useRef<string>(undefined);
  /** The last text that began on the screen. Saved, but only listed after it leaves the screen. */
  const draftId = useRef<string>(undefined);
  const unsaved = useRef<{ id: string; text: string; timeout: number }>(undefined);
  const levels = useRef<number[]>([]);

  function setOpenId(id: string | undefined) {
    latestOpenId.current = id;
    setRenderedOpenId(id);
  }

  function saveNow() {
    if (!unsaved.current) return;
    const { id, text, timeout } = unsaved.current;
    clearTimeout(timeout);
    unsaved.current = undefined;
    history.save(id, text);
  }

  function discardUnsaved() {
    clearTimeout(unsaved.current?.timeout);
    unsaved.current = undefined;
  }

  /** Puts another text on the screen. The one that was there stays in the history. */
  function show(next: string, id: string | undefined) {
    saveNow();
    draftId.current = undefined;
    latestText.current = next;
    setRenderedText(next);
    setOpenId(id);
  }

  function setText(next: string) {
    // What comes after an empty text is a new one, so the history keeps the previous.
    if (next.trim() === "") return show(next, undefined);
    latestText.current = next;
    setRenderedText(next);
    const id = latestOpenId.current ?? String(Date.now());
    if (id !== latestOpenId.current) draftId.current = id;
    setOpenId(id);
    discardUnsaved();
    unsaved.current = { id, text: next, timeout: window.setTimeout(saveNow, SAVE_DELAY_MS) };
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

  async function copy(copied: string): Promise<boolean> {
    const isDone = await run("copy_text", { text: copied });
    if (isDone) setCopiedText(copied);
    return isDone;
  }

  async function start(): Promise<boolean> {
    if (!microphone.selected) return false;
    levels.current = [];
    return run("start_dictation", { microphoneId: microphone.selected.id });
  }

  async function startNew() {
    // Only then, to leave the text alone if the microphone fails.
    if (await start()) show("", undefined);
  }

  function remove(id: string) {
    if (id === latestOpenId.current) {
      discardUnsaved();
      show("", undefined);
    }
    history.remove(id);
  }

  function clearHistory() {
    discardUnsaved();
    const id = latestOpenId.current;
    const isDraft = id !== undefined && id === draftId.current;
    const isPinned = history.entries.some((entry) => entry.id === id && entry.isPinned);
    if (!isDraft && !isPinned) show("", undefined);
    history.clear();
    // What is on the screen stays, so it must still be saved.
    if (id !== undefined && (isDraft || isPinned)) history.save(id, latestText.current);
  }

  useTauriEvent<DictationState>("dictation-state", setState);
  useTauriEvent<number>("dictation-level", (peak) => {
    levels.current = addPeak(levels.current, peak);
  });
  useTauriEvent<string>("dictation-text", (phrase) => {
    const current = latestText.current;
    const separator = current === "" || /\s$/.test(current) ? "" : " ";
    // At once: a key pressed before the phrase is on the screen would erase it.
    flushSync(() => setText(current + separator + phrase));
    // Dictated with the window out of sight, the app may be quit right after.
    saveNow();
  });
  // Not when a recording or a failure ends it, to leave the clipboard alone.
  useTauriEvent("dictation-completed", () => {
    if (latestText.current.trim() !== "") void copy(latestText.current);
  });
  useEffect(() => {
    if (isTauri()) void invoke<DictationState>("get_dictation_state").then(setState);
  }, []);
  const latestSaveNow = useRef(saveNow);
  useEffect(() => {
    latestSaveNow.current = saveNow;
  });
  useEffect(() => {
    const save = () => latestSaveNow.current();
    const saveIfHidden = () => document.visibilityState === "hidden" && save();
    window.addEventListener("blur", save);
    document.addEventListener("visibilitychange", saveIfHidden);
    return () => {
      window.removeEventListener("blur", save);
      document.removeEventListener("visibilitychange", saveIfHidden);
    };
  }, []);

  return {
    state,
    levels,
    text,
    isCopied: text !== "" && copiedText === text,
    setText,
    clear: () => show("", undefined),
    start: () => void startNew(),
    continueText: () => void start(),
    pause: () => {
      const isDoubleClick =
        state.status === "listening" && Date.now() - state.sinceMs < DOUBLE_CLICK_MS;
      if (!isDoubleClick) void run("pause_dictation");
    },
    resume: () => void run("resume_dictation"),
    finish: () => void run("finish_dictation"),
    copy: () => void copy(latestText.current),
    history: {
      entries: history.entries.filter(({ id }) => id !== openId || id !== draftId.current),
      openId,
      // The screen may have changes that the entry does not have yet.
      copy: (entry) => copy(entry.id === latestOpenId.current ? latestText.current : entry.text),
      open: (entry) => {
        if (entry.id !== latestOpenId.current) show(entry.text, entry.id);
      },
      setPinned: history.setPinned,
      remove,
      clear: clearHistory,
    },
  };
}
