import { ChevronLeft, ChevronRight } from "lucide-react";
import { useState } from "react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { formatDayInput, fromDay, parseDayInput, toDay } from "@/lib/day";
import { getFirstWeekday } from "@/lib/week";
import { isInRange, sortRange, type Range } from "../filter-ranges";
import { RangeField } from "./RangeField";

type End = "from" | "to";

/** First letter of each weekday, as in `S M T W T F S` from Sunday, which is 0. */
function weekdayInitials(language: string, firstWeekday: number): string[] {
  // 2026-01-04 was a Sunday.
  return Array.from({ length: 7 }, (_, index) =>
    new Date(2026, 0, 4 + firstWeekday + index).toLocaleDateString(language, { weekday: "narrow" }),
  );
}

const shared = {
  format: formatDayInput,
  parse: parseDayInput,
  // A shorter year could be the start of a longer one.
  isComplete: (text: string) => /\d{4}$/.test(text.trim()),
};

const fieldClass = (isActive: boolean) =>
  cn("w-27", isActive ? "border-primary" : "border-line-control");

type DayRangePickerProps = {
  range: Range<string>;
  onChange: (range: Range<string>) => void;
};

/** Two fields and a calendar, which fills the last focused one. */
export function DayRangePicker({ range, onChange }: DayRangePickerProps) {
  const [end, setEnd] = useState<End>("from");
  const { t, language } = useI18n();
  const texts = t.recordings.filters;
  const firstWeekday = getFirstWeekday(language);
  const placeholder = t.formats.datePlaceholder;
  const [month, setMonth] = useState(() => {
    const day = range.to ?? range.from;
    const date = day ? fromDay(day) : new Date();
    return new Date(date.getFullYear(), date.getMonth(), 1);
  });

  const today = toDay(new Date());
  const year = month.getFullYear();
  const monthIndex = month.getMonth();
  const dayCount = new Date(year, monthIndex + 1, 0).getDate();
  const days = Array.from({ length: dayCount }, (_, index) =>
    toDay(new Date(year, monthIndex, index + 1)),
  );
  const hasLimit = range.from !== undefined || range.to !== undefined;

  function setTyped(target: End, day: string | undefined) {
    onChange({ ...range, [target]: day });
    if (day) setMonth(new Date(fromDay(day).getFullYear(), fromDay(day).getMonth(), 1));
  }

  function pick(day: string) {
    if (end === "from") {
      // A start after the end begins another range.
      const to = range.to !== undefined && range.to < day ? undefined : range.to;
      onChange({ from: day, to });
      setEnd("to");
    } else {
      onChange(sortRange({ ...range, to: day }));
    }
  }

  return (
    <div className="flex w-full flex-col gap-2.5 pt-1">
      <div className="flex items-center gap-2 text-sm text-muted">
        {texts.from}
        <RangeField
          {...shared}
          placeholder={placeholder}
          label={texts.startDate}
          value={range.from}
          className={fieldClass(end === "from")}
          onFocus={() => setEnd("from")}
          onChange={(day) => setTyped("from", day)}
        />
        {texts.to}
        <RangeField
          {...shared}
          placeholder={placeholder}
          label={texts.endDate}
          value={range.to}
          className={fieldClass(end === "to")}
          onFocus={() => setEnd("to")}
          onChange={(day) => setTyped("to", day)}
        />
      </div>
      <div className="w-63 rounded-lg border border-line p-2">
        <div className="flex items-center justify-between pb-1.5">
          <button
            type="button"
            aria-label={texts.previousMonth}
            onClick={() => setMonth(new Date(year, monthIndex - 1, 1))}
            className="grid size-7 place-items-center rounded-sm text-muted hover:bg-surface-hover hover:text-foreground"
          >
            <ChevronLeft size={14} aria-hidden="true" />
          </button>
          <span aria-live="polite" className="text-sm font-semibold">
            {month.toLocaleDateString(language, { month: "long", year: "numeric" })}
          </span>
          <button
            type="button"
            aria-label={texts.nextMonth}
            disabled={toDay(new Date(year, monthIndex + 1, 1)) > today}
            onClick={() => setMonth(new Date(year, monthIndex + 1, 1))}
            className="grid size-7 place-items-center rounded-sm text-muted hover:bg-surface-hover hover:text-foreground disabled:pointer-events-none disabled:opacity-40"
          >
            <ChevronRight size={14} aria-hidden="true" />
          </button>
        </div>
        <div className="grid grid-cols-7 gap-y-0.5 text-center text-xs">
          {weekdayInitials(language, firstWeekday).map((weekday, index) => (
            <span key={index} aria-hidden="true" className="pb-1 text-2xs text-faint">
              {weekday}
            </span>
          ))}
          {days.map((day, index) => {
            const isEnd = day === range.from || day === range.to;
            return (
              <button
                key={day}
                type="button"
                // With the keyboard, typing in the fields replaces dozens of stops.
                tabIndex={-1}
                aria-label={formatDayInput(day)}
                aria-pressed={isEnd}
                disabled={day > today}
                onClick={() => pick(day)}
                style={
                  index === 0
                    ? { gridColumnStart: ((month.getDay() - firstWeekday + 7) % 7) + 1 }
                    : undefined
                }
                className={cn(
                  "h-7 rounded-sm disabled:pointer-events-none disabled:text-faint disabled:opacity-50",
                  isEnd
                    ? "bg-foreground font-semibold text-background"
                    : hasLimit && day <= today && isInRange(day, range)
                      ? "bg-surface-active text-foreground hover:bg-line-control"
                      : "text-nav hover:bg-surface-hover",
                  day === today && !isEnd && "font-semibold text-primary",
                )}
              >
                {index + 1}
              </button>
            );
          })}
        </div>
      </div>
    </div>
  );
}
