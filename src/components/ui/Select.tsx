import * as DropdownMenu from "@radix-ui/react-dropdown-menu";
import { Check, ChevronDown, Search } from "lucide-react";
import { type KeyboardEvent, useEffect, useRef, useState } from "react";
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
  /** Texts of a field that filters a long list. Without them, there is none. */
  search?: SearchTexts;
};

type SearchTexts = { label: string; empty: string };

/** Picks one of the options from a menu. */
export function Select<T extends string>({
  label,
  value,
  options,
  onChange,
  disabled = false,
  onOpenChange,
  search,
}: SelectProps<T>) {
  const [isOpen, setIsOpen] = useState(false);
  const selected = options.find((option) => option.value === value);

  return (
    <DropdownMenu.Root
      modal={false}
      open={isOpen}
      onOpenChange={(next) => {
        setIsOpen(next);
        onOpenChange?.(next);
      }}
    >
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
          // Otherwise, a dialog around it would not let the list scroll.
          onWheel={(event) => event.stopPropagation()}
          className={cn(
            "z-50 flex max-h-(--radix-dropdown-menu-content-available-height) min-w-(--radix-dropdown-menu-trigger-width) flex-col rounded-lg border border-line-strong bg-menu p-1.25 shadow-menu",
            // Of a fixed width, so that it stays in place while the user types.
            search ? "w-100 max-w-[calc(100vw-2rem)]" : "overflow-y-auto",
          )}
        >
          <Options
            value={value}
            options={options}
            search={search}
            onChange={(next) => {
              setIsOpen(false);
              onChange(next);
            }}
          />
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  );
}

type OptionsProps<T extends string> = Pick<
  SelectProps<T>,
  "value" | "options" | "onChange" | "search"
>;

/** Mounted only while the menu is open, so that the search is forgotten. */
function Options<T extends string>({ value, options, onChange, search }: OptionsProps<T>) {
  const [term, setTerm] = useState("");
  const field = useRef<HTMLInputElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const hasSearch = search !== undefined;

  // Also when the options only come after the menu is open.
  useEffect(() => {
    if (hasSearch) field.current?.focus();
  }, [hasSearch]);

  const words = hasSearch ? term.toLowerCase().split(/\s+/) : [];
  const found = options.filter(({ label }) => {
    const text = label.toLowerCase();
    return words.every((word) => text.includes(word));
  });

  function handleFieldKey(event: KeyboardEvent) {
    if (event.key === "Escape") return;
    // The menu would take the letters to jump between the options.
    event.stopPropagation();
    if (event.key === "Enter") {
      event.preventDefault();
      const first = found.find((option) => !option.disabled);
      if (term.trim() && first) onChange(first.value);
    } else if (event.key === "ArrowDown" || event.key === "Tab") {
      event.preventDefault();
      list.current
        ?.querySelector<HTMLElement>("[role=menuitemradio]:not([data-disabled])")
        ?.focus();
    }
  }

  function handleListKey(event: KeyboardEvent) {
    const first = list.current?.querySelector("[role=menuitemradio]:not([data-disabled])");
    if (event.key !== "ArrowUp" || event.target !== first) return;
    event.preventDefault();
    field.current?.focus();
  }

  /** The mouse would take the focus from the search. */
  const keepFocus = hasSearch
    ? (event: { preventDefault: () => void }) => event.preventDefault()
    : undefined;

  return (
    <>
      {search && (
        <label className="mb-1.25 flex h-8.5 shrink-0 items-center gap-2 rounded-md border border-line-control bg-surface px-2.5 focus-within:border-primary">
          <Search size={14} strokeWidth={1.75} aria-hidden="true" className="shrink-0 text-faint" />
          <input
            ref={field}
            type="search"
            aria-label={search.label}
            placeholder={search.label}
            value={term}
            spellCheck={false}
            onChange={(event) => {
              setTerm(event.target.value);
              // The first ones found would be out of sight.
              if (list.current) list.current.scrollTop = 0;
            }}
            onKeyDown={handleFieldKey}
            className="min-w-0 flex-1 bg-transparent text-md text-foreground outline-none placeholder:text-faint [&::-webkit-search-cancel-button]:hidden"
          />
        </label>
      )}
      <DropdownMenu.RadioGroup
        ref={list}
        value={value}
        onValueChange={(next) => onChange(next as T)}
        onKeyDown={hasSearch ? handleListKey : undefined}
        className={cn("flex flex-col", hasSearch && "scroll-area max-h-80 min-h-0")}
      >
        {found.map((option) => (
          <DropdownMenu.RadioItem
            key={option.value}
            value={option.value}
            disabled={option.disabled}
            onPointerMove={keepFocus}
            onPointerLeave={keepFocus}
            className="flex h-8.5 shrink-0 items-center gap-2.5 rounded-sm px-2.5 text-md text-soft outline-none hover:bg-surface-hover data-disabled:opacity-40 data-highlighted:bg-surface-hover data-highlighted:text-foreground"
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
      {search && found.length === 0 && (
        <span role="status" className="px-2.5 py-2 text-md text-muted">
          {search.empty}
        </span>
      )}
    </>
  );
}
