import { cn } from "@/lib/cn";

type SwitchProps = {
  /** Read by screen readers, since the visible label is elsewhere. */
  label: string;
  isOn: boolean;
  onChange: (isOn: boolean) => void;
  disabled?: boolean;
};

export function Switch({ label, isOn, onChange, disabled = false }: SwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={isOn}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!isOn)}
      className={cn(
        "relative h-5 w-9 shrink-0 rounded-full border transition-colors duration-150 disabled:opacity-40",
        isOn ? "border-primary bg-primary" : "border-line-control bg-surface-hover",
      )}
    >
      <span
        className={cn(
          "absolute top-0.5 left-0.5 size-3.5 rounded-full transition-transform duration-150",
          isOn ? "translate-x-3.75 bg-primary-foreground" : "bg-muted",
        )}
      />
    </button>
  );
}
