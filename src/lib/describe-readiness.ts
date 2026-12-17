import type { AudioSource, AudioSources } from "./use-audio-sources";

// Loading takes a few milliseconds; assuming success avoids flashing a warning.
const isUsable = (source: AudioSource) => source.isLoading || source.selected !== undefined;

/** What can be recorded with the devices available now. Completed by the word "gravar". */
export function describeReadiness({ microphone, system }: AudioSources): { headline: string } {
  const hasMicrophone = isUsable(microphone);
  const hasSystem = isUsable(system);

  if (hasMicrophone && hasSystem) return { headline: "Tudo pronto para" };
  if (hasMicrophone || hasSystem) return { headline: "Pronto para" };
  return { headline: "Sem dispositivos para" };
}
