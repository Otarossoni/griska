import type { AudioSources } from "./use-audio-sources";

export const audioSourceLabels: Record<keyof AudioSources, { direction: string; name: string }> = {
  microphone: { direction: "Entrada", name: "Microfone" },
  system: { direction: "Saída", name: "Áudio do sistema" },
};
