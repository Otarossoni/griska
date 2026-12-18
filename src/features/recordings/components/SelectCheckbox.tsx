import { Check } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import type { Recording } from "@/lib/recording";
import type { Selection } from "../use-selection";

type SelectCheckboxProps = {
  recording: Recording;
  selection: Selection;
  className?: string;
};

/** Appears when hovering the closest `group/item`, or always while selecting. */
export function SelectCheckbox({ recording, selection, className }: SelectCheckboxProps) {
  const { t } = useI18n();
  if (!selection.isSelectable(recording)) return null;
  const isSelected = selection.isSelected(recording.id);

  return (
    <button
      type="button"
      role="checkbox"
      aria-checked={isSelected}
      aria-label={t.recordings.select(recording.title)}
      onClick={(event) => selection.toggle(recording.id, event.shiftKey)}
      className={cn(
        "absolute grid size-6 place-items-center rounded-sm border transition-opacity duration-120 group-hover/item:opacity-100 focus-visible:opacity-100",
        isSelected
          ? "border-primary bg-primary text-primary-foreground"
          : "border-muted bg-background/80 hover:border-foreground",
        !selection.isSelecting && "opacity-0",
        className,
      )}
    >
      {isSelected && <Check size={14} strokeWidth={3} aria-hidden="true" />}
    </button>
  );
}
