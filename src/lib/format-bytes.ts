import { getLanguage } from "@/i18n/i18n";

const UNITS = ["B", "KB", "MB", "GB", "TB", "PB"];

/** Formats bytes in 1024 steps, with the separators of the language (e.g. `149.6 GB`). */
export function formatBytes(bytes: number): string {
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }

  const formatted = value.toLocaleString(getLanguage(), { maximumFractionDigits: value < 10 ? 2 : 1 });
  return `${formatted} ${UNITS[unit]}`;
}
