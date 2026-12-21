/** Whether a key belongs to something else, such as a field, an open menu or a dialog. */
export function isTakenElsewhere(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target.isContentEditable) return true;
  return (
    target.closest("input, textarea, select, [role=menu], [role=dialog], [role=alertdialog]") !== null
  );
}

/** F2 or Del, alone. */
export function recordingKey(event: KeyboardEvent): "rename" | "delete" | undefined {
  const hasModifier = event.ctrlKey || event.altKey || event.metaKey || event.shiftKey;
  if (event.defaultPrevented || hasModifier || isTakenElsewhere(event.target)) return undefined;
  if (event.key === "F2") return "rename";
  if (event.key === "Delete") return "delete";
  return undefined;
}

/** Shown next to the actions that they do. */
export const RECORDING_KEYS = { rename: "F2", delete: "Del" } as const;

/**
 * Tells a component to do something each time the number grows, but not when it mounts: it may
 * mount again after doing it, as a title does after a rename.
 */
export function isNewRequest(handled: { current: number }, requests: number): boolean {
  if (requests === handled.current) return false;
  handled.current = requests;
  return true;
}
