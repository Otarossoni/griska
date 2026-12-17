/** Calendar days as `2026-12-09`, in the local time zone. They sort as text. */

const pad = (value: number) => String(value).padStart(2, "0");

export const toDay = (date: Date) =>
  `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;

/** Midnight in the local time zone. `new Date(day)` would use UTC. */
export const fromDay = (day: string) => new Date(`${day}T00:00`);

/** Formats a day as `09/12/2026`. */
export const formatDayInput = (day: string) => day.split("-").reverse().join("/");

/**
 * Reads `9/12/2026`. Also accepts `9/12/26`, and `9/12` for the current year.
 * Undefined when it is not a day that exists.
 */
export function parseDayInput(text: string, now = new Date()): string | undefined {
  const match = /^(\d{1,2})\/(\d{1,2})(?:\/(\d{4}|\d{2}))?$/.exec(text.trim());
  if (!match) return undefined;
  const [, date, month, year = String(now.getFullYear())] = match;
  const day = `${year.padStart(4, "20")}-${pad(Number(month))}-${pad(Number(date))}`;
  const parsed = fromDay(day);
  // Some engines turn 31/02 into 03/03.
  return !Number.isNaN(parsed.getTime()) && toDay(parsed) === day ? day : undefined;
}
