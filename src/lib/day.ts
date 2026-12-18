import { getMessages } from "@/i18n/i18n";

/** Calendar days as `2026-12-09`, in the local time zone. They sort as text. */

const pad = (value: number) => String(value).padStart(2, "0");

export const toDay = (date: Date) =>
  `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;

/** Midnight in the local time zone. `new Date(day)` would use UTC. */
export const fromDay = (day: string) => new Date(`${day}T00:00`);

/**
 * Formats a day as `09/12/2026` or, in a language that puts the month first, `12/09/2026`. The
 * separator is the one of the language, as in `09.12.2026`.
 */
export function formatDayInput(day: string): string {
  const [year, month, date] = day.split("-");
  const { dateOrder, dateSeparator } = getMessages().formats;
  const fields = dateOrder === "mdy" ? [month, date, year] : [date, month, year];
  return fields.join(dateSeparator);
}

/**
 * Reads `9/12/2026`, in the order of `formatDayInput`. Also accepts `9/12/26`, and `9/12` for the
 * current year. The fields may be split by `/`, `.` or `-`, and `9.12.` may end with one.
 * Undefined when it is not a day that exists.
 */
export function parseDayInput(text: string, now = new Date()): string | undefined {
  const match = /^(\d{1,2})[/.-](\d{1,2})(?:[/.-](\d{4}|\d{2}))?[/.-]?$/.exec(text.trim());
  if (!match) return undefined;
  const [, first, second, year = String(now.getFullYear())] = match;
  const isMonthFirst = getMessages().formats.dateOrder === "mdy";
  const [date, month] = isMonthFirst ? [second, first] : [first, second];
  const day = `${year.padStart(4, "20")}-${pad(Number(month))}-${pad(Number(date))}`;
  const parsed = fromDay(day);
  // Some engines turn 31/02 into 03/03.
  return !Number.isNaN(parsed.getTime()) && toDay(parsed) === day ? day : undefined;
}
