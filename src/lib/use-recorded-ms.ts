import { useEffect, useState } from "react";
import type { ActiveRecording } from "./use-recorder";

/** Time recorded, without the pauses. Changes 4 times per second while recording. */
export function useRecordedMs({
  recordedMs,
  sinceMs,
}: Pick<ActiveRecording, "recordedMs" | "sinceMs">): number {
  const [now, setNow] = useState(Date.now);
  const isPaused = sinceMs === null;

  useEffect(() => {
    if (isPaused) return;
    const interval = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(interval);
  }, [isPaused]);

  return recordedMs + (isPaused ? 0 : Math.max(0, now - sinceMs));
}
