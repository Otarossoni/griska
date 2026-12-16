import { useEffect, useRef, useState, type CSSProperties } from "react";
import { cn } from "@/lib/cn";

/** Each change makes the player prepare the audio again, so they are sent in groups. */
const SEND_INTERVAL_MS = 60;

type VolumeSliderProps = {
  label: string;
  /** From 0 to 1. */
  value: number;
  disabled: boolean;
  onChange: (volume: number) => void;
  className?: string;
};

export function VolumeSlider({ label, value, disabled, onChange, className }: VolumeSliderProps) {
  /** Shown instead of `value` until the player answers with the last change. */
  const [draft, setDraft] = useState<number>();
  const isDragging = useRef(false);
  const unsent = useRef<number>(undefined);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const shown = draft ?? value;

  useEffect(() => {
    if (!isDragging.current && unsent.current === undefined) setDraft(undefined);
  }, [value]);
  useEffect(() => () => clearTimeout(timer.current), []);

  function send() {
    timer.current = undefined;
    if (unsent.current === undefined) return;
    onChange(unsent.current);
    unsent.current = undefined;
    timer.current = setTimeout(() => sendLatest.current(), SEND_INTERVAL_MS);
  }
  const sendLatest = useRef(send);
  sendLatest.current = send;

  function release() {
    isDragging.current = false;
    clearTimeout(timer.current);
    send();
  }

  return (
    <input
      type="range"
      aria-label={label}
      min={0}
      max={100}
      value={Math.round(shown * 100)}
      disabled={disabled}
      onPointerDown={() => (isDragging.current = true)}
      onChange={(event) => {
        const next = event.target.valueAsNumber / 100;
        setDraft(next);
        unsent.current = next;
        if (timer.current === undefined) send();
      }}
      onPointerUp={release}
      onPointerCancel={release}
      onBlur={release}
      style={{ "--fill": shown } as CSSProperties}
      className={cn("slider", className)}
    />
  );
}
