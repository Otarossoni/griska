import { cn } from "@/lib/cn";
import type { SelectOption } from "./Select";

type SegmentedControlProps<T extends string> = {
  label: string;
  /** `undefined` while loading. */
  value: T | undefined;
  options: SelectOption<T>[];
  onChange: (value: T) => void;
};

/** Picks one of two or three short options, all in view. */
export function SegmentedControl<T extends string>({
  label,
  value,
  options,
  onChange,
}: SegmentedControlProps<T>) {
  return (
    <div
      role="group"
      aria-label={label}
      className="flex overflow-hidden rounded-md border border-line-control"
    >
      {options.map((option) => {
        const isSelected = option.value === value;
        return (
          <button
            key={option.value}
            type="button"
            aria-pressed={isSelected}
            disabled={value === undefined || option.disabled}
            onClick={() => onChange(option.value)}
            className={cn(
              "h-7.5 px-3 text-sm font-medium -outline-offset-2 transition-colors duration-120 disabled:opacity-50",
              isSelected ? "bg-surface-active text-foreground" : "text-muted hover:text-foreground",
            )}
          >
            {option.label}
          </button>
        );
      })}
    </div>
  );
}
