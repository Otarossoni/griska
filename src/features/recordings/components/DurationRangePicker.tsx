import { formatDuration, parseDuration } from "@/lib/format-duration";
import type { Range } from "../filter-ranges";
import { RangeField } from "./RangeField";

const shared = {
  placeholder: "h:mm:ss",
  format: formatDuration,
  parse: parseDuration,
  className: "w-27 border-line-control focus:border-primary",
};

type DurationRangePickerProps = {
  /** In seconds. */
  range: Range<number>;
  onChange: (range: Range<number>) => void;
};

export function DurationRangePicker({ range, onChange }: DurationRangePickerProps) {
  return (
    <div className="flex w-full items-center gap-2 pt-1 text-sm text-muted">
      De
      <RangeField
        {...shared}
        label="Duração mínima"
        value={range.from}
        onChange={(from) => onChange({ ...range, from })}
      />
      até
      <RangeField
        {...shared}
        label="Duração máxima"
        value={range.to}
        onChange={(to) => onChange({ ...range, to })}
      />
    </div>
  );
}
