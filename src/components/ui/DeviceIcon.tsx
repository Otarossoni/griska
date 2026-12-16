import { Mic, Volume2 } from "lucide-react";
import type { AudioSources } from "@/lib/use-audio-sources";

const icons = { microphone: Mic, system: Volume2 };

export function DeviceIcon({ kind }: { kind: keyof AudioSources }) {
  const Icon = icons[kind];
  return <Icon size={17} strokeWidth={1.75} aria-hidden="true" className="shrink-0" />;
}
