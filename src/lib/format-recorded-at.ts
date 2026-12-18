import { getLanguage, getMessages } from "@/i18n/i18n";
import { getClock } from "./clock";

const DAY_MS = 24 * 60 * 60 * 1000;

const startOfDay = (date: Date) =>
  new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();

/** Calendar days since a date: 0 for today, 1 for yesterday. */
export function daysSince(isoDate: string, now = new Date()): number {
  // Rounded because days with a daylight saving change do not last 24 hours.
  return Math.round((startOfDay(now) - startOfDay(new Date(isoDate))) / DAY_MS);
}

/** `14:30` or `2:30 PM`. Rust writes it the same way in the titles of the recordings. */
function formatTime(date: Date): string {
  const hours = date.getHours();
  const minutes = String(date.getMinutes()).padStart(2, "0");
  if (getClock() === "24h") return `${String(hours).padStart(2, "0")}:${minutes}`;
  return `${hours % 12 || 12}:${minutes} ${hours < 12 ? "AM" : "PM"}`;
}

/** Formats a date as `Dec 9`, with the year when it is not the current one. */
export function formatDay(date: Date, now = new Date()): string {
  const month = date.toLocaleDateString(getLanguage(), { month: "short" }).replace(".", "");
  const year = date.getFullYear() === now.getFullYear() ? undefined : date.getFullYear();
  return getMessages().formats.day(date.getDate(), month, year);
}

/** Formats a date as `Today, 10:02 AM`, `Yesterday, 3:30 PM` or `Dec 9, 2:00 PM`. */
export function formatRecordedAt(isoDate: string, now = new Date()): string {
  const date = new Date(isoDate);
  const time = formatTime(date);
  const daysAgo = daysSince(isoDate, now);
  const { formats } = getMessages();

  if (daysAgo === 0) return formats.today(time);
  if (daysAgo === 1) return formats.yesterday(time);
  return `${formatDay(date, now)}, ${time}`;
}

/** Formats a date as `December 16, 2026 · 2:30 PM`. */
export function formatFullDate(isoDate: string): string {
  const date = new Date(isoDate);
  const day = date.toLocaleDateString(getLanguage(), { dateStyle: "long" });
  return `${day} · ${formatTime(date)}`;
}
