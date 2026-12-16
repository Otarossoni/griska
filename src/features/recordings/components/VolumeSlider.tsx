import { useState } from "react";
import { cn } from "@/lib/cn";

type VolumeSliderProps = {
  label: string;
  /** From 0 to 1. */
  value: number;
  disabled: boolean;
  onChange: (volume: number) => void;
  className?: string;
};

export function VolumeSlider({ label, value, disabled, onChange, className }: VolumeSliderProps) {
  /** Followed while dragging, because the player answers a moment later. */
  const [draft, setDraft] = useState<number>();
  const release = () => setDraft(undefined);

  return (
    <input
      type="range"
      aria-label={label}
      min={0}
      max={100}
      value={Math.round((draft ?? value) * 100)}
      disabled={disabled}
      onChange={(event) => {
        const next = event.target.valueAsNumber / 100;
        setDraft(next);
        onChange(next);
      }}
      onPointerUp={release}
      onKeyUp={release}
      onBlur={release}
      className={cn("accent-primary disabled:opacity-50", className)}
    />
  );
}
