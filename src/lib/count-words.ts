import { getMessages } from "@/i18n/i18n";

/** Formats how many words a text has, as `1 word` or `12 words`. */
export function countWords(text: string): string {
  const count = text.split(/\s+/).filter(Boolean).length;
  return getMessages().formats.words(count);
}
