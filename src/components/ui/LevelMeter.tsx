import { cn } from "@/lib/cn";

const BAR_HEIGHTS = [4, 6, 8, 10, 7];

/** Availability indicator shaped like a meter. It does not measure sound yet. */
export function LevelMeter({ isAvailable }: { isAvailable: boolean }) {
  return (
    <span
      role="img"
      aria-label={isAvailable ? "Disponível" : "Indisponível"}
      className="flex h-2.5 shrink-0 items-end gap-0.5"
    >
      {BAR_HEIGHTS.map((height) => (
        <span
          key={height}
          className={cn("w-0.5 rounded-2xs", isAvailable ? "bg-primary" : "bg-meter-off")}
          style={{ height }}
        />
      ))}
    </span>
  );
}
