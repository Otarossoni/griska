const DAY_MS = 24 * 60 * 60 * 1000;

const startOfDay = (date: Date) =>
  new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();

/** Formats a date as `Hoje, 10:02`, `Ontem, 15:30` or `9 dez, 14:00`. */
export function formatRecordedAt(isoDate: string, now = new Date()): string {
  const date = new Date(isoDate);
  const time = date.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
  // Rounded because days with a daylight saving change do not last 24 hours.
  const daysAgo = Math.round((startOfDay(now) - startOfDay(date)) / DAY_MS);

  if (daysAgo === 0) return `Hoje, ${time}`;
  if (daysAgo === 1) return `Ontem, ${time}`;

  const month = date.toLocaleDateString("pt-BR", { month: "short" }).replace(".", "");
  const year = date.getFullYear() === now.getFullYear() ? "" : ` ${date.getFullYear()}`;
  return `${date.getDate()} ${month}${year}, ${time}`;
}

/** Formats a date as `16 de dezembro de 2026 · 14:30`. */
export function formatFullDate(isoDate: string): string {
  const date = new Date(isoDate);
  const day = date.toLocaleDateString("pt-BR", { day: "numeric", month: "long", year: "numeric" });
  const time = date.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
  return `${day} · ${time}`;
}
