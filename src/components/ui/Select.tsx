import * as DropdownMenu from "@radix-ui/react-dropdown-menu";
import { Check, ChevronDown } from "lucide-react";
import { cn } from "@/lib/cn";

/** Looks of the closed field. The width is up to who uses it. */
export const selectTriggerClass =
  "flex h-8.5 items-center justify-between gap-3 rounded-md border border-line-control bg-surface pr-2.5 pl-3 text-md transition-colors duration-120 hover:border-line-control-hover disabled:pointer-events-none disabled:opacity-50";

export type SelectOption<T extends string> = {
  value: T;
  label: string;
  disabled?: boolean;
};

type SelectProps<T extends string> = {
  /** Read by screen readers, since the visible label is elsewhere. */
  label: string;
  /** `undefined` shows an empty field, as while loading. */
  value: T | undefined;
  options: SelectOption<T>[];
  onChange: (value: T) => void;
  disabled?: boolean;
  /** To ask for the options only when they are needed. */
  onOpenChange?: (isOpen: boolean) => void;
};

/** Picks one of a few options from a menu. */
export function Select<T extends string>({
  label,
  value,
  options,
  onChange,
  disabled = false,
  onOpenChange,
}: SelectProps<T>) {
  const selected = options.find((option) => option.value === value);

  return (
    <DropdownMenu.Root modal={false} onOpenChange={onOpenChange}>
      <DropdownMenu.Trigger
        disabled={disabled}
        aria-label={`${label}: ${selected?.label ?? ""}`}
        className={cn(selectTriggerClass, "min-w-60")}
      >
        <span className="truncate">{selected?.label}</span>
        <ChevronDown size={13} strokeWidth={2} className="shrink-0 text-muted" aria-hidden="true" />
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content
          align="end"
          sideOffset={6}
          collisionPadding={12}
          className="z-50 flex max-h-(--radix-dropdown-menu-content-available-height) min-w-(--radix-dropdown-menu-trigger-width) flex-col overflow-y-auto rounded-lg border border-line-strong bg-menu p-1.25 shadow-menu"
        >
          <DropdownMenu.RadioGroup
            value={value}
            onValueChange={(next) => onChange(next as T)}
            className="flex flex-col"
          >
            {options.map((option) => (
              <DropdownMenu.RadioItem
                key={option.value}
                value={option.value}
                disabled={option.disabled}
                className="flex h-8.5 shrink-0 items-center gap-2.5 rounded-sm px-2.5 text-md text-soft outline-none data-disabled:opacity-40 data-highlighted:bg-surface-hover data-highlighted:text-foreground"
              >
                <span className="flex-1 truncate">{option.label}</span>
                <span className="size-3.5 shrink-0 text-primary">
                  <DropdownMenu.ItemIndicator>
                    <Check size={14} strokeWidth={2.2} aria-hidden="true" />
                  </DropdownMenu.ItemIndicator>
                </span>
              </DropdownMenu.RadioItem>
            ))}
          </DropdownMenu.RadioGroup>
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  );
}
