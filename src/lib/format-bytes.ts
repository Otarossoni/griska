import { getLanguage, getMessages } from "@/i18n/i18n";

/** Formats bytes in 1024 steps, as the language writes them: `149.6 GB`, or `149,6 Go` in French. */
export function formatBytes(bytes: number): string {
  const units = getMessages().formats.units.bytes;
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }

  const formatted = value.toLocaleString(getLanguage(), { maximumFractionDigits: value < 10 ? 2 : 1 });
  return `${formatted} ${units[unit]}`;
}
