/**
 * Languages of the interface. To add one: write its catalog in `locales/`, register it in
 * `i18n.ts`, and add it here and to `Language` in src-tauri/src/i18n/mod.rs.
 */
export const languages = ["pt-BR", "en", "de", "es", "fr", "it", "ru"] as const;

/** Mirrors `Language` in src-tauri/src/i18n/mod.rs. */
export type Language = (typeof languages)[number];

/** For a system whose language the app does not have. */
export const FALLBACK_LANGUAGE: Language = "en";

/** Each one in its own language, so that it can be found by who speaks it. */
export const languageNames: Record<Language, string> = {
  "pt-BR": "Português (Brasil)",
  en: "English",
  de: "Deutsch",
  es: "Español",
  fr: "Français",
  it: "Italiano",
  ru: "Русский",
};

export function isLanguage(value: unknown): value is Language {
  return languages.includes(value as Language);
}

/** Takes a tag such as `pt-BR`, `pt-PT` or `en-US`. Undefined for another language. */
export function languageFromTag(tag: string): Language | undefined {
  const primary = tag.split(/[-_.]/)[0]?.toLowerCase();
  if (primary === "pt") return "pt-BR";
  return languages.find((language) => language === primary);
}

/** The first language of the browser that the app has. */
export function browserLanguage(): Language {
  for (const tag of navigator.languages) {
    const language = languageFromTag(tag);
    if (language) return language;
  }
  return FALLBACK_LANGUAGE;
}
