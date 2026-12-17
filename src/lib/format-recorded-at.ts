const DAY_MS = 24 * 60 * 60 * 1000;

const startOfDay = (date: Date) =>
  new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();

/** Calendar days since a date: 0 for today, 1 for yesterday. */
export function daysSince(isoDate: string, now = new Date()): number {
  // Rounded because days with a daylight saving change do not last 24 hours.
  return Math.round((startOfDay(now) - startOfDay(new Date(isoDate))) / DAY_MS);
}

/** Formats a date as `9 dez`, with the year when it is not the current one. */
export function formatDay(date: Date, now = new Date()): string {
  const month = date.toLocaleDateString("pt-BR", { month: "short" }).replace(".", "");
  const year = date.getFullYear() === now.getFullYear() ? "" : ` ${date.getFullYear()}`;
  return `${date.getDate()} ${month}${year}`;
}

/** Formats a date as `Hoje, 10:02`, `Ontem, 15:30` or `9 dez, 14:00`. */
export function formatRecordedAt(isoDate: string, now = new Date()): string {
  const date = new Date(isoDate);
  const time = date.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
  const daysAgo = daysSince(isoDate, now);

  if (daysAgo === 0) return `Hoje, ${time}`;
  if (daysAgo === 1) return `Ontem, ${time}`;
  return `${formatDay(date, now)}, ${time}`;
}

/** Formats a date as `16 de dezembro de 2026 · 14:30`. */
export function formatFullDate(isoDate: string): string {
  const date = new Date(isoDate);
  const day = date.toLocaleDateString("pt-BR", { day: "numeric", month: "long", year: "numeric" });
  const time = date.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
  return `${day} · ${time}`;
}
