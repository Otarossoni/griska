import { getMessages } from "@/i18n/i18n";
import type { AudioSource, AudioSources } from "./use-audio-sources";

// Loading takes a few milliseconds; assuming success avoids flashing a warning.
const isUsable = (source: AudioSource) => source.isLoading || source.selected !== undefined;

/** What can be recorded with the devices available now. Completed by `home.action`, "record". */
export function describeReadiness({ microphone, system }: AudioSources): { headline: string } {
  const hasMicrophone = isUsable(microphone);
  // Left out on purpose, so nothing is missing without it.
  const hasSystem = system.isOff ? hasMicrophone : isUsable(system);

  const { readiness } = getMessages().home;
  if (hasMicrophone && hasSystem) return { headline: readiness.all };
  if (hasMicrophone || hasSystem) return { headline: readiness.some };
  return { headline: readiness.none };
}
