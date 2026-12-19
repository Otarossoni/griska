import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { Settings } from "./use-settings";
import { useTauriEvent } from "./use-tauri-event";

export type ShortcutAction = "record" | "pause" | "dictate";

type Keys = {
  /** As the system calls them. `null` without any. */
  label: string | null;
  /** Why they do not work. */
  problem: string | null;
};

type AllKeys = Record<ShortcutAction, Keys>;

/**
 * Who decides the keys: the app, the app with a question from the system, only the system, or
 * nobody. Mirrors `Support` in src-tauri/src/shortcuts/mod.rs.
 */
type Support = "app" | "prompt" | "system" | "none";

const settingOf = {
  record: "recordShortcut",
  pause: "pauseShortcut",
  dictate: "dictateShortcut",
} as const;

/** The settings keep what the user chose. The keys in use come from Rust, and may be others. */
export function useShortcuts(
  settings: Settings | undefined,
  save: (change: Partial<Settings>) => void,
  onError: (message: string) => void,
) {
  /** `undefined` while loading. */
  const [support, setSupport] = useState<Support>();
  const [keys, setKeys] = useState<AllKeys>();
  /** The system may be asking the user. */
  const [isWaiting, setIsWaiting] = useState(false);
  useTauriEvent<AllKeys>("shortcuts-changed", setKeys);

  useEffect(() => {
    if (!isTauri()) return setSupport("none");
    void invoke<{ support: Support; keys: AllKeys }>("get_shortcuts").then((overview) => {
      setSupport(overview.support);
      setKeys(overview.keys);
    });
  }, []);

  /** Returns whether it was done. The user may have said no to the system. */
  async function ask(command: string, args?: Record<string, unknown>): Promise<boolean> {
    setIsWaiting(true);
    try {
      return (await invoke<boolean | null>(command, args)) ?? true;
    } catch (error) {
      onError(String(error));
      return false;
    } finally {
      setIsWaiting(false);
    }
  }

  async function turn(isOn: boolean) {
    if (!settings) return;
    const {
      recordShortcut: record,
      pauseShortcut: pause,
      dictateShortcut: dictate,
    } = settings;
    const isDone = await (isOn
      ? ask("turn_shortcuts_on", { record, pause, dictate })
      : ask("turn_shortcuts_off"));
    if (isDone) save({ shortcuts: isOn });
  }

  async function change(action: ShortcutAction, trigger: string | null) {
    if (await ask("change_shortcut", { action, trigger })) save({ [settingOf[action]]: trigger });
  }

  return {
    support,
    keys,
    isWaiting,
    turn: (isOn: boolean) => void turn(isOn),
    change: (action: ShortcutAction, trigger: string | null) => void change(action, trigger),
    openSystem: () => void invoke("configure_shortcuts"),
  };
}
