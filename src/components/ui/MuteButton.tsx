import { Button } from "@/components/ui/Button";
import { DeviceIcon } from "@/components/ui/DeviceIcon";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import type { SourceStatus } from "@/lib/use-recorder";

type MuteButtonProps = {
  source: SourceStatus;
  onChange: (muted: boolean) => void;
  isDisabled: boolean;
  className?: string;
};

/** Turns a source of the recording off or on again. Nothing for a source that was lost. */
export function MuteButton({ source, onChange, isDisabled, className }: MuteButtonProps) {
  const { t } = useI18n();
  const { kind, isLost, isMuted } = source;
  if (isLost) return null;
  const { name } = t.audioSources[kind];
  const label = isMuted ? t.recordingBar.turnOn(name) : t.recordingBar.turnOff(name);
  return (
    <Button
      size="xs"
      aria-label={label}
      title={label}
      onClick={() => onChange(!isMuted)}
      disabled={isDisabled}
      className={cn(isMuted && "text-warning", className)}
    >
      <DeviceIcon kind={kind} isOff={isMuted} />
    </Button>
  );
}
