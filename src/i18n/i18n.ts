import { invoke, isTauri } from "@tauri-apps/api/core";
import { useSyncExternalStore } from "react";
import { browserLanguage, isLanguage, type Language } from "./languages";
import { de } from "./locales/de";
import { en } from "./locales/en";
import { es } from "./locales/es";
import { fr } from "./locales/fr";
import { it } from "./locales/it";
import { ptBR, type Messages } from "./locales/pt-BR";
import { ru } from "./locales/ru";

const catalogs: Record<Language, Messages> = { "pt-BR": ptBR, en, de, es, fr, it, ru };

/**
 * A copy of the language in use, read before the first render. Rust says which one it is a moment
 * later, and the window would flash in another language meanwhile.
 */
const STORAGE_KEY = "griska.language";

let current: Language = storedLanguage();
const listeners = new Set<() => void>();
document.documentElement.lang = current;

function storedLanguage(): Language {
  const stored = localStorage.getItem(STORAGE_KEY);
  return isLanguage(stored) ? stored : browserLanguage();
}

/**
 * The language in use, for code outside components. The whole app renders again when it changes,
 * so that code runs again too.
 */
export function getLanguage(): Language {
  return current;
}

/** The texts in the language in use, for code outside components. */
export function getMessages(): Messages {
  return catalogs[current];
}

export function setLanguage(language: Language): void {
  if (language === current) return;
  current = language;
  localStorage.setItem(STORAGE_KEY, language);
  // Screen readers and the spelling of the text fields follow it.
  document.documentElement.lang = language;
  for (const listener of listeners) listener();
}

/** Uses the language that Rust resolved from the settings and the system. */
export async function syncLanguage(choice: Language | null): Promise<void> {
  if (isTauri()) setLanguage(await invoke<Language>("get_language"));
  else setLanguage(choice ?? browserLanguage());
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** The texts in the language in use. Renders again when it changes. */
export function useI18n(): { t: Messages; language: Language } {
  const language = useSyncExternalStore(subscribe, getLanguage);
  return { t: catalogs[language], language };
}
