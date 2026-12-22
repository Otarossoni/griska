import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { syncLanguage } from "@/i18n/i18n";
import type { Language } from "@/i18n/languages";
import { type ClockChoice, syncClock } from "./clock";
import type { AudioFormat } from "./recording";
import type { Provider } from "./use-summary";
import { applyTheme, storedTheme, type Theme } from "./theme";
import { useTauriEvent } from "./use-tauri-event";

export type TranscriptionMode = "manual" | "automatic";

/** What closing the window does while the tray icon is shown. Without the icon, it quits. */
export type CloseAction = "tray" | "quit" | "ask";

/** When the pill is on the screen. `busy` is during a recording or a dictation, with the window away. */
export type PillMode = "always" | "busy" | "off";

/** Where the pill is on the screen. */
export type PillPosition =
  | "top-left"
  | "top"
  | "top-right"
  | "bottom-left"
  | "bottom"
  | "bottom-right"
  | "left"
  | "right";

/** Mirrors `Settings` in src-tauri/src/settings.rs. */
export type Settings = {
  audioFormat: AudioFormat;
  transcription: TranscriptionMode;
  /** Shows the icon next to the clock. */
  tray: boolean;
  onClose: CloseAction;
  theme: Theme;
  /** Of the interface. `null` follows the operating system. */
  language: Language | null;
  /** Of the times on the screen and in the titles of new recordings. */
  clock: ClockChoice;
  /** `null` follows the default of the system, as for the output. */
  microphoneId: string | null;
  /** Output whose sound is recorded. */
  systemId: string | null;
  /** Whether recordings include the sound of the computer. */
  captureSystem: boolean;
  /** Title of the next recordings, with `{date}` and `{time}`. Empty follows the default one. */
  titlePattern: string;
  /** Whether the user must confirm before a recording stops. */
  confirmStop: boolean;
  pillMode: PillMode;
  pillPosition: PillPosition;
  /** Shows the result in the window when the pill, the tray or a shortcut ends a recording. */
  opensRecording: boolean;
  /**
   * Whether the system notifies when a recording starts and when it is saved, if nothing on the
   * screen says so. One that stops by itself always notifies.
   */
  notifiesRecording: boolean;
  /** Whether keys start, pause and stop a recording or a dictation from any program. */
  shortcuts: boolean;
  /** As in `Meta+Alt+R`. `null` for no keys. On Wayland, the desktop has the last word. */
  recordShortcut: string | null;
  /** For the recording or the dictation in progress. */
  pauseShortcut: string | null;
  dictateShortcut: string | null;
  /** Where the transcripts and the summaries become notes. `null` when Obsidian is not connected. */
  obsidianVault: string | null;
  /** Inside the vault. */
  obsidianFolder: string;
  /** Markdown file that the notes of the transcripts follow. `null` for the ones of the app. */
  obsidianTemplate: string | null;
  /** Whether a transcript is sent as soon as it is ready. */
  obsidianAuto: boolean;
  /** As `obsidianTemplate`, for the summaries. */
  obsidianSummaryTemplate: string | null;
  /** Whether a summary is sent as soon as it is ready. Has nothing to do with the transcripts. */
  obsidianSummaryAuto: boolean;
  /** Who writes the summaries. `null` when no one is connected. */
  summaryProvider: Provider | null;
  summaryModel: string | null;
  /** The last one used with each provider that was left for another. */
  summaryModels: Partial<Record<Provider, string>>;
  /** Whether a summary is made as soon as a transcript is ready. */
  summaryAuto: boolean;
  /** Whether the welcome of a new installation is over. */
  onboarded: boolean;
};

/** Settings are saved as soon as they change. */
export function useSettings(onError: (message: string) => void) {
  const [settings, setSettings] = useState<Settings>();
  /** Never behind, even when two changes come before a render. */
  const latest = useRef<Settings>(undefined);
  /** What is in the file. */
  const saved = useRef<Settings>(undefined);
  /** One save at a time, so that an older one never ends up in the file. */
  const queue = useRef(Promise.resolve());

  function show(next: Settings) {
    latest.current = next;
    setSettings(next);
  }

  useEffect(() => {
    function load(loaded: Settings) {
      saved.current = loaded;
      show(loaded);
    }
    if (isTauri()) void invoke<Settings>("get_settings").then(load);
    else
      load({
        audioFormat: "flac",
        transcription: "automatic",
        tray: true,
        onClose: "tray",
        theme: storedTheme(),
        language: null,
        clock: "system",
        microphoneId: null,
        systemId: null,
        captureSystem: true,
        titlePattern: "",
        confirmStop: true,
        pillMode: "always",
        pillPosition: "right",
        opensRecording: true,
        notifiesRecording: true,
        shortcuts: true,
        recordShortcut: "Meta+Ctrl+Alt+G",
        pauseShortcut: "Meta+Ctrl+Alt+P",
        dictateShortcut: "Meta+Ctrl+Alt+D",
        obsidianVault: null,
        obsidianFolder: "Griska",
        obsidianTemplate: null,
        obsidianAuto: true,
        obsidianSummaryTemplate: null,
        obsidianSummaryAuto: false,
        summaryProvider: null,
        summaryModel: null,
        summaryModels: {},
        summaryAuto: false,
        onboarded: true,
      });
  }, []);

  /** Saves every change made until now. If it fails, the screen goes back to what is saved. */
  async function saveLatest() {
    const next = latest.current;
    const previous = saved.current;
    if (!next || !previous || next === previous) return;
    try {
      if (isTauri()) await invoke("save_settings", { settings: next });
    } catch (error) {
      show(previous);
      applyTheme(previous.theme);
      onError(String(error));
      return;
    }
    saved.current = next;
    // After saving, because Rust only then knows the language and the clock.
    if (next.language !== previous.language) await syncLanguage(next.language);
    // The language matters too, for a system that does not say its clock.
    if (next.clock !== previous.clock || next.language !== previous.language)
      await syncClock(next.clock);
  }

  function save(change: Partial<Settings>) {
    if (!latest.current) return;
    const next = { ...latest.current, ...change };
    show(next);
    applyTheme(next.theme);
    // A failure in one save must not keep the next ones from running.
    queue.current = queue.current.then(saveLatest).catch(console.error);
  }

  // In a new installation, the system did not take them.
  useTauriEvent("shortcuts-refused", () => save({ shortcuts: false }));

  return { settings, save };
}
