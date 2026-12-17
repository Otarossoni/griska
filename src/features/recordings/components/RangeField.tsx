import { useState } from "react";
import { cn } from "@/lib/cn";

type RangeFieldProps<T> = {
  label: string;
  placeholder: string;
  value: T | undefined;
  format: (value: T) => string;
  /** Undefined when the text is not a value. */
  parse: (text: string) => T | undefined;
  /** Whether a text can be used before leaving the field. Always, by default. */
  isComplete?: (text: string) => boolean;
  onChange: (value: T | undefined) => void;
  onFocus?: () => void;
  className: string;
};

/** One end of a custom range. Leaving the field formats what was typed, or undoes it. */
export function RangeField<T>({
  label,
  placeholder,
  value,
  format,
  parse,
  isComplete = () => true,
  onChange,
  onFocus,
  className,
}: RangeFieldProps<T>) {
  /** What is being typed. */
  const [draft, setDraft] = useState<string>();

  function handleChange(text: string) {
    setDraft(text);
    const next = parse(text);
    if (text.trim() === "") onChange(undefined);
    else if (next !== undefined && isComplete(text)) onChange(next);
  }

  function handleBlur() {
    const next = draft === undefined ? undefined : parse(draft);
    if (next !== undefined) onChange(next);
    setDraft(undefined);
  }

  return (
    <input
      type="text"
      autoComplete="off"
      aria-label={label}
      placeholder={placeholder}
      maxLength={10}
      value={draft ?? (value === undefined ? "" : format(value))}
      onChange={(event) => handleChange(event.target.value)}
      onFocus={onFocus}
      onBlur={handleBlur}
      className={cn(
        "h-8 rounded-md border bg-transparent px-2.5 text-sm text-foreground outline-none placeholder:text-faint",
        className,
      )}
    />
  );
}
