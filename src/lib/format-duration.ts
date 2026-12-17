/** Formats seconds as `m:ss`, or `h:mm:ss` from one hour on. */
export function formatDuration(totalSeconds: number): string {
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor(totalSeconds / 60) % 60;
  const seconds = String(Math.floor(totalSeconds) % 60).padStart(2, "0");

  return hours > 0
    ? `${hours}:${String(minutes).padStart(2, "0")}:${seconds}`
    : `${minutes}:${seconds}`;
}

/**
 * Reads `h:mm:ss`, `m:ss` or only seconds. An empty part is zero, and an excess goes to the
 * next unit: `90` is 1:30. Undefined when it is not a duration.
 */
export function parseDuration(text: string): number | undefined {
  const trimmed = text.trim();
  if (!/^\d+(:\d*){0,2}$/.test(trimmed)) return undefined;
  return trimmed.split(":").reduce((total, part) => total * 60 + Number(part), 0);
}
