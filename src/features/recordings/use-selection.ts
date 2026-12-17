import { useEffect, useState } from "react";
import type { Recording } from "@/lib/recording";

/** A recording still being saved cannot be deleted. */
const isSelectable = ({ state }: Recording) => state !== "converting";

/**
 * Recordings marked for a bulk action. Only those in `items` count, so that nothing hidden by
 * the search or the filters is affected.
 */
export function useSelection(items: Recording[]) {
  const [ids, setIds] = useState<ReadonlySet<string>>(new Set());
  /** Where a range starts. */
  const [anchor, setAnchor] = useState<string>();

  const selectable = items.filter(isSelectable);
  const selected = selectable.filter(({ id }) => ids.has(id));
  const isSelecting = selected.length > 0;

  function clear() {
    setIds(new Set());
    setAnchor(undefined);
  }

  function toggle(id: string, isRange: boolean) {
    const end = selectable.findIndex((recording) => recording.id === id);
    if (end < 0) return;
    const start = selectable.findIndex((recording) => recording.id === anchor);
    // Starts from what is visible, so that hidden marks do not come back later.
    const next = new Set(selected.map((recording) => recording.id));

    if (isRange && start >= 0) {
      const range = selectable.slice(Math.min(start, end), Math.max(start, end) + 1);
      for (const recording of range) next.add(recording.id);
    } else if (!next.delete(id)) {
      next.add(id);
    }
    setIds(next);
    setAnchor(id);
  }

  useEffect(() => {
    if (!isSelecting) return;
    function handleKeyDown(event: KeyboardEvent) {
      // An open dialog or menu handles the key first.
      if (event.key === "Escape" && !event.defaultPrevented) clear();
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [isSelecting]);

  return {
    selected,
    isSelecting,
    selectableCount: selectable.length,
    isSelectable,
    isSelected: (id: string) => selected.some((recording) => recording.id === id),
    toggle,
    selectAll: () => setIds(new Set(selectable.map(({ id }) => id))),
    clear,
  };
}

export type Selection = ReturnType<typeof useSelection>;
