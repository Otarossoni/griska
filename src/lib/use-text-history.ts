import { useRef, type KeyboardEvent } from "react";

/** Typing without a pause this long is undone at once. */
const TYPING_PAUSE_MS = 600;

type TextHistory = {
  /** Call before each change, with the text that it replaces. */
  record: (previous: string, isTyping?: boolean) => void;
  /** The text to go to with Ctrl+Z, Ctrl+Shift+Z or Ctrl+Y. `undefined` for any other key. */
  onKey: (event: KeyboardEvent, current: string) => string | undefined;
};

/**
 * Undo and redo for a field whose text also changes from code, which the history of the web view
 * loses track of.
 */
export function useTextHistory(): TextHistory {
  const past = useRef<string[]>([]);
  const future = useRef<string[]>([]);
  const lastTypedAt = useRef(0);

  function record(previous: string, isTyping = false) {
    const now = Date.now();
    const isSameStep = isTyping && now - lastTypedAt.current < TYPING_PAUSE_MS;
    lastTypedAt.current = isTyping ? now : 0;
    if (!isSameStep) past.current.push(previous);
    future.current = [];
  }

  function move(from: string[], to: string[], current: string) {
    lastTypedAt.current = 0;
    let next = from.pop();
    // A step may have ended in the same text, as after removing spaces.
    while (next === current) next = from.pop();
    if (next !== undefined) to.push(current);
    return next;
  }

  function onKey(event: KeyboardEvent, current: string) {
    const key = event.key.toLowerCase();
    if (!event.ctrlKey || event.altKey || (key !== "z" && key !== "y")) return undefined;
    event.preventDefault();
    const isRedo = key === "y" || event.shiftKey;
    return isRedo
      ? move(future.current, past.current, current)
      : move(past.current, future.current, current);
  }

  return { record, onKey };
}
