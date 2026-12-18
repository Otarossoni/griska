import * as Popover from "@radix-ui/react-popover";
import { ListFilter, X } from "lucide-react";
import type { ReactNode } from "react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import {
  filterGroups,
  filterLabel,
  listActiveFilters,
  NO_FILTERS,
  toggleCustom,
  toggleOption,
} from "../library-filters";
import type { Library } from "../use-library";
import { DayRangePicker } from "./DayRangePicker";
import { DurationRangePicker } from "./DurationRangePicker";

type OptionButtonProps = {
  isActive: boolean;
  isDimmed?: boolean;
  onClick: () => void;
  children: ReactNode;
};

function OptionButton({ isActive, isDimmed = false, onClick, children }: OptionButtonProps) {
  return (
    <button
      type="button"
      aria-pressed={isActive}
      onClick={onClick}
      className={cn(
        "flex h-7.5 items-center gap-1.5 rounded-md border px-2.5 text-sm",
        isActive
          ? "border-foreground bg-foreground text-background"
          : "border-line-control text-nav hover:border-line-control-hover hover:bg-surface-hover",
        isDimmed && "opacity-50",
      )}
    >
      {children}
    </button>
  );
}

/** Button with every filter, followed by the active ones. */
export function FilterMenu({ library }: { library: Library }) {
  const { filters, setFilters, countMatches } = library;
  const { days, seconds } = filters;
  const activeFilters = listActiveFilters(filters);
  const { t } = useI18n();
  const texts = t.recordings.filters;

  return (
    <div role="group" aria-label={texts.label} className="flex flex-wrap items-center gap-1.5">
      <Popover.Root>
        <Popover.Trigger asChild>
          <Button size="sm" className="text-nav">
            <ListFilter size={14} strokeWidth={1.75} aria-hidden="true" />
            {texts.label}
          </Button>
        </Popover.Trigger>
        <Popover.Portal>
          <Popover.Content
            align="start"
            sideOffset={6}
            collisionPadding={12}
            aria-label={texts.label}
            className="scroll-area z-40 flex max-h-(--radix-popover-content-available-height) w-116 flex-col gap-3.5 rounded-xl border border-line-strong bg-menu p-3.5 shadow-menu outline-none"
          >
            {filterGroups.map((group) => (
              <div
                key={group.id}
                role="group"
                aria-label={filterLabel.group(group)}
                className="flex flex-wrap gap-1.5"
              >
                <span aria-hidden="true" className="w-full text-xs text-muted">
                  {filterLabel.group(group)}
                </span>
                {group.options.map((option) => {
                  const isActive = filters.options.includes(option.id);
                  const count = countMatches(group, option);
                  return (
                    <OptionButton
                      key={option.id}
                      isActive={isActive}
                      isDimmed={!isActive && count === 0}
                      onClick={() => setFilters(toggleOption(filters, group, option.id))}
                    >
                      {filterLabel.option(option)}
                      <span className="text-2xs opacity-65">{count}</span>
                    </OptionButton>
                  );
                })}
                {group.custom && (
                  <OptionButton
                    isActive={filters[group.custom] !== undefined}
                    onClick={() => setFilters(toggleCustom(filters, group))}
                  >
                    {texts.custom}
                  </OptionButton>
                )}
                {group.custom === "days" && days && (
                  <DayRangePicker
                    range={days}
                    onChange={(next) => setFilters({ ...filters, days: next })}
                  />
                )}
                {group.custom === "seconds" && seconds && (
                  <DurationRangePicker
                    range={seconds}
                    onChange={(next) => setFilters({ ...filters, seconds: next })}
                  />
                )}
              </div>
            ))}
          </Popover.Content>
        </Popover.Portal>
      </Popover.Root>

      {activeFilters.map(({ key, label, remove }) => (
        <button
          key={key}
          type="button"
          aria-label={texts.remove(label)}
          onClick={() => setFilters(remove)}
          className="flex h-7 items-center gap-1.5 rounded-full border border-line-control bg-surface-active pr-2 pl-3 text-sm text-soft hover:border-line-control-hover"
        >
          {label}
          <X size={12} aria-hidden="true" className="text-muted" />
        </button>
      ))}
      {activeFilters.length > 0 && (
        <Button variant="ghost" size="xs" onClick={() => setFilters(NO_FILTERS)}>
          {t.common.clear}
        </Button>
      )}
    </div>
  );
}
