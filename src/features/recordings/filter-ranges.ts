import { fromDay } from "@/lib/day";
import { formatDay } from "@/lib/format-recorded-at";

/** Both ends are included. A missing end has no limit. */
export type Range<T> = { from?: T; to?: T };

/** Ends typed in the wrong order still make a range. */
export function sortRange<T extends string | number>({ from, to }: Range<T>): Range<T> {
  const isReversed = from !== undefined && to !== undefined && from > to;
  return isReversed ? { from: to, to: from } : { from, to };
}

export function isInRange<T extends string | number>(value: T, range: Range<T>): boolean {
  const { from, to } = sortRange(range);
  return (from === undefined || value >= from) && (to === undefined || value <= to);
}

/** Formats as `1 a 10 dez`. Undefined without limits. */
export function formatDayRange(range: Range<string>): string | undefined {
  const { from, to } = sortRange(range);
  if (from && to) {
    if (from === to) return formatDay(fromDay(to));
    const isSameMonth = from.slice(0, 7) === to.slice(0, 7);
    const start = isSameMonth ? fromDay(from).getDate() : formatDay(fromDay(from));
    return `${start} a ${formatDay(fromDay(to))}`;
  }
  if (from) return `Desde ${formatDay(fromDay(from))}`;
  return to && `Até ${formatDay(fromDay(to))}`;
}

/** Formats seconds as `34 s`, `2 min 34 s` or `1 h 5 min`. */
function formatLength(total: number): string {
  const parts = [
    [Math.floor(total / 3600), "h"],
    [Math.floor(total / 60) % 60, "min"],
    [total % 60, "s"],
  ] as const;
  const used = parts.filter(([amount]) => amount > 0);
  return used.map(([amount, unit]) => `${amount} ${unit}`).join(" ") || "0 s";
}

/** Formats a range of seconds as `5 a 20 min` or `30 s a 2 min 34 s`. Undefined without limits. */
export function formatDurationRange(range: Range<number>): string | undefined {
  const { from, to } = sortRange(range);
  if (from !== undefined && to !== undefined) {
    if (from === to) return formatLength(to);
    if (to < 60) return `${from} a ${to} s`;
    const isWholeMinutes = from > 0 && to < 3600 && from % 60 === 0 && to % 60 === 0;
    return `${isWholeMinutes ? from / 60 : formatLength(from)} a ${formatLength(to)}`;
  }
  if (from !== undefined) return `${formatLength(from)} ou mais`;
  return to === undefined ? undefined : `Até ${formatLength(to)}`;
}
