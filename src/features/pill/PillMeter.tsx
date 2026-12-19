import { useState } from "react";
import { cn } from "@/lib/cn";
import { toLoudness } from "@/lib/loudness";
import { useTauriEvent } from "@/lib/use-tauri-event";

const BAR_COUNT = 5;
const MIN_HEIGHT = 4;
const MAX_HEIGHT = 14;

/** Even, so that a centered bar fills whole pixels. Otherwise it leaves traces behind it. */
function barHeight(level: number): number {
  return MIN_HEIGHT + 2 * Math.round((level * (MAX_HEIGHT - MIN_HEIGHT)) / 2);
}

type PillMeterProps<T> = {
  /** Brings the levels, 10 times per second. */
  event: string;
  toPeak: (payload: T) => number;
  isPaused: boolean;
  /** Color of the bars. */
  className: string;
};

/** The last half second of a sound. Keeps the levels to itself, because they change often. */
export function PillMeter<T>({ event, toPeak, isPaused, className }: PillMeterProps<T>) {
  const [levels, setLevels] = useState(() => Array<number>(BAR_COUNT).fill(0));
  useTauriEvent<T>(event, (payload) =>
    setLevels((previous) => [...previous.slice(1), toLoudness(toPeak(payload))]),
  );

  return (
    <span aria-hidden="true" className="flex h-3.5 items-center gap-0.5">
      {levels.map((level, index) => (
        <span
          // The bars never change places.
          key={index}
          className={cn("w-0.75 rounded-2xs", isPaused ? "bg-warning" : className)}
          style={{ height: barHeight(isPaused ? 0 : level) }}
        />
      ))}
    </span>
  );
}
