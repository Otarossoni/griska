import { invoke, isTauri } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import { useTauriEvent } from "./use-tauri-event";

/** Mirrors `Provider` in src-tauri/src/summary/mod.rs. */
export type Provider = "openai" | "anthropic" | "deepseek" | "openrouter";

/** Who gets the text and charges for it. */
export const providerNames: Record<Provider, string> = {
  openai: "OpenAI",
  anthropic: "Anthropic",
  deepseek: "DeepSeek",
  openrouter: "OpenRouter",
};

/** To choose one: Claude is better known than who makes it. */
export const providerLabels: Record<Provider, string> = {
  openai: "OpenAI",
  anthropic: "Claude (Anthropic)",
  deepseek: "DeepSeek",
  openrouter: "OpenRouter",
};

/** Mirrors `ProviderModel` in src-tauri/src/summary/mod.rs. */
export type ProviderModel = {
  id: string;
  /** `YYYY-MM-DD`, once it is announced. */
  shutdownDate: string | null;
};

/** Mirrors `Summary` in src-tauri/src/summary/mod.rs. */
export type Summary = {
  provider: Provider;
  model: string;
  /** ISO 8601 date and time. */
  createdAt: string;
  overview: string;
  /** The ones that fit the conversation, if any. */
  sections: { title: string; paragraphs: string[]; bullets: string[] }[];
};

type Failure = {
  message: string;
  /** Whether only another model can solve it. */
  needsModel: boolean;
};

/** Mirrors `SummaryState` in src-tauri/src/summary/mod.rs. */
type SummaryState = { active: string | null; queued: string[]; errors: Record<string, Failure> };

/** Summary of a recording. The work happens in Rust, even with the screen closed. */
export function useSummary(id: string) {
  const [state, setState] = useState<SummaryState>();
  /** `null` when there is none, and `undefined` while loading. */
  const [summary, setSummary] = useState<Summary | null>();
  /** Whether there is a new one, which was not read yet. Until then, it would seem that there is none. */
  const [isReading, setIsReading] = useState(false);
  /** Of the last read, so that a slower one before it is ignored. */
  const reads = useRef(0);

  const load = useCallback(async () => {
    if (!isTauri()) return;
    reads.current += 1;
    const read = reads.current;
    const next = await invoke<Summary | null>("get_summary", { id });
    if (read === reads.current) setSummary(next);
  }, [id]);

  useEffect(() => void load(), [load]);
  useEffect(() => {
    // An event that comes first is newer.
    if (isTauri()) {
      void invoke<SummaryState>("get_summary_state").then((next) =>
        setState((current) => current ?? next),
      );
    }
  }, []);
  useTauriEvent<SummaryState>("summary-state", setState);
  useTauriEvent<string>("summary-saved", (saved) => {
    if (saved !== id) return;
    setIsReading(true);
    void load().finally(() => setIsReading(false));
  });

  return {
    summary,
    isBusy: isReading || state?.active === id || state?.queued.includes(id) === true,
    error: state?.errors[id],
    start: () => void invoke("summarize_recording", { id }),
    cancel: () => void invoke("cancel_summary", { id }),
  };
}
