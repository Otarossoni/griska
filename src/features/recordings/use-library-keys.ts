import { useEffect, useState } from "react";
import { recordingKey } from "@/lib/key-target";
import type { Recording } from "@/lib/recording";
import type { Selection } from "./use-selection";

/** What a key asked for, waiting for the user to confirm it. */
export type KeyRequest =
  | { action: "rename"; recording: Recording }
  | { action: "delete"; recordings: Recording[] };

/** Marks the element of each recording, so that a key knows which one has the focus. */
export const RECORDING_ID_ATTRIBUTE = "data-recording-id";

function focusedRecording(items: Recording[]): Recording | undefined {
  const element = document.activeElement?.closest(`[${RECORDING_ID_ATTRIBUTE}]`);
  const id = element?.getAttribute(RECORDING_ID_ATTRIBUTE);
  return items.find((recording) => recording.id === id);
}

/**
 * F2 renames and Del deletes the selected recordings or, with none selected, the one with the
 * focus. Both ask first.
 */
export function useLibraryKeys(items: Recording[], selection: Selection) {
  const [request, setRequest] = useState<KeyRequest>();

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      const action = recordingKey(event);
      if (!action) return;
      const focused = focusedRecording(items);
      const targets = selection.isSelecting ? selection.selected : focused ? [focused] : [];

      if (action === "rename") {
        const [recording] = targets;
        if (targets.length !== 1 || !recording) return;
        event.preventDefault();
        setRequest({ action: "rename", recording });
        return;
      }
      // Its files are not final yet.
      const recordings = targets.filter(selection.isSelectable);
      if (recordings.length === 0) return;
      event.preventDefault();
      setRequest({ action: "delete", recordings });
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  });

  return { request, close: () => setRequest(undefined) };
}
