import { invoke, isTauri } from "@tauri-apps/api/core";
import { useSyncExternalStore } from "react";

/** How the time is written: `2:30 PM` or `14:30`. */
type Clock = "12h" | "24h";

/** The setting. Mirrors `Clock` in src-tauri/src/i18n/mod.rs. */
export type ClockChoice = Clock | "system";

/**
 * A copy of the clock in use, read before the first render. Rust says which one it is a moment
 * later, and the times would change on the screen meanwhile.
 */
const STORAGE_KEY = "griska.clock";

let current: Clock = storedClock();
const listeners = new Set<() => void>();

function storedClock(): Clock {
  const stored = localStorage.getItem(STORAGE_KEY);
  return stored === "12h" || stored === "24h" ? stored : browserClock();
}

function browserClock(): Clock {
  const { hour12 } = new Intl.DateTimeFormat(undefined, { hour: "numeric" }).resolvedOptions();
  return hour12 ? "12h" : "24h";
}

/** The clock in use, for code outside components. `App` renders again when it changes. */
export function getClock(): Clock {
  return current;
}

export function setClock(clock: Clock): void {
  if (clock === current) return;
  current = clock;
  localStorage.setItem(STORAGE_KEY, clock);
  for (const listener of listeners) listener();
}

/** Uses the clock that Rust resolved from the settings and the system. */
export async function syncClock(choice: ClockChoice): Promise<void> {
  if (isTauri()) setClock(await invoke<Clock>("get_clock"));
  else setClock(choice === "system" ? browserClock() : choice);
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** The clock in use. Renders again when it changes. */
export function useClock(): Clock {
  return useSyncExternalStore(subscribe, getClock);
}
