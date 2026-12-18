import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";

const BAR_HEIGHTS = [4, 6, 8, 10, 7];

type LevelMeterProps = {
  isAvailable: boolean;
  /** From 0 to 1. Without it, the meter only tells whether the device is available. */
  level?: number;
};

export function LevelMeter({ isAvailable, level = 1 }: LevelMeterProps) {
  const litBars = isAvailable ? Math.round(level * BAR_HEIGHTS.length) : 0;
  const { t } = useI18n();

  return (
    <span
      role="img"
      aria-label={isAvailable ? t.common.available : t.common.unavailable}
      className="flex h-2.5 shrink-0 items-end gap-0.5"
    >
      {BAR_HEIGHTS.map((height, index) => (
        <span
          key={height}
          className={cn("w-0.5 rounded-2xs", index < litBars ? "bg-primary" : "bg-meter-off")}
          style={{ height }}
        />
      ))}
    </span>
  );
}
