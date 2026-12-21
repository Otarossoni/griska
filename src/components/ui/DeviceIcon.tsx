import { Mic, MicOff, Volume2, VolumeOff } from "lucide-react";
import type { AudioSources } from "@/lib/use-audio-sources";

const icons = { microphone: Mic, system: Volume2 };
const offIcons = { microphone: MicOff, system: VolumeOff };

type DeviceIconProps = {
  kind: keyof AudioSources;
  /** Crossed out. */
  isOff?: boolean;
};

export function DeviceIcon({ kind, isOff = false }: DeviceIconProps) {
  const Icon = (isOff ? offIcons : icons)[kind];
  return <Icon size={17} strokeWidth={1.75} aria-hidden="true" className="shrink-0" />;
}
