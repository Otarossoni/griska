import { getMessages } from "@/i18n/i18n";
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

/** Formats as `Dec 1 to Dec 10`, or `1 a 10 dez` in Portuguese. Undefined without limits. */
export function formatDayRange(range: Range<string>): string | undefined {
  const { formats } = getMessages();
  const { from, to } = sortRange(range);
  if (from && to) {
    if (from === to) return formatDay(fromDay(to));
    const isSameMonth = from.slice(0, 7) === to.slice(0, 7);
    const start =
      isSameMonth && formats.shortensSameMonth
        ? fromDay(from).getDate()
        : formatDay(fromDay(from));
    return formats.range(start, formatDay(fromDay(to)));
  }
  if (from) return formats.since(formatDay(fromDay(from)));
  return to && formats.upTo(formatDay(fromDay(to)));
}

/** Formats seconds as `34 s`, `2 min 34 s` or `1 h 5 min`. */
function formatLength(total: number): string {
  const { units } = getMessages().formats;
  const parts = [
    [Math.floor(total / 3600), units.hour],
    [Math.floor(total / 60) % 60, units.minute],
    [total % 60, units.second],
  ] as const;
  const used = parts.filter(([amount]) => amount > 0);
  return used.map(([amount, unit]) => `${amount} ${unit}`).join(" ") || `0 ${units.second}`;
}

/** Formats a range of seconds as `5 to 20 min` or `30 s to 2 min 34 s`. Undefined without limits. */
export function formatDurationRange(range: Range<number>): string | undefined {
  const { formats } = getMessages();
  const { from, to } = sortRange(range);
  if (from !== undefined && to !== undefined) {
    if (from === to) return formatLength(to);
    if (to < 60) return formats.range(from, formatLength(to));
    const isWholeMinutes = from > 0 && to < 3600 && from % 60 === 0 && to % 60 === 0;
    return formats.range(isWholeMinutes ? from / 60 : formatLength(from), formatLength(to));
  }
  if (from !== undefined) return formats.orMore(formatLength(from));
  return to === undefined ? undefined : formats.upTo(formatLength(to));
}
