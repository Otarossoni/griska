import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { useI18n } from "@/i18n/i18n";
import { useClock } from "./clock";

/** Mirrors `TitlePreview` in src-tauri/src/commands.rs. */
export type TitlePreview = {
  title: string;
  /** Used when the pattern is empty. */
  defaultPattern: string;
  date: string;
  time: string;
};

/** How the pattern looks in a recording that starts now. Rust writes it, as in the recordings. */
export function useTitlePreview(pattern: string): TitlePreview | undefined {
  const [preview, setPreview] = useState<TitlePreview>();
  const { language } = useI18n();
  const clock = useClock();

  useEffect(() => {
    if (!isTauri()) return;
    let isCurrent = true;
    invoke<TitlePreview>("preview_title", { pattern })
      .then((next) => {
        if (isCurrent) setPreview(next);
      })
      .catch(console.error);
    return () => {
      isCurrent = false;
    };
  }, [pattern, language, clock]);

  return preview;
}
