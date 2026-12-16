import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { AudioSources } from "./use-audio-sources";

type Waveforms = Partial<Record<keyof AudioSources, number[]>>;

/** Detailed amplitudes of each track, on one scale. Undefined until the audio is read. */
export function useWaveforms(id: string): Waveforms | undefined {
  const [waveforms, setWaveforms] = useState<Waveforms>();

  useEffect(() => {
    if (!isTauri()) return;
    let isActive = true;
    setWaveforms(undefined);
    invoke<[keyof AudioSources, number[]][]>("get_waveforms", { id })
      .then((tracks) => {
        if (!isActive) return;
        const loudest = Math.max(...tracks.flatMap(([, levels]) => levels)) || 1;
        setWaveforms(
          Object.fromEntries(
            tracks.map(([kind, levels]) => [kind, levels.map((level) => level / loudest)]),
          ),
        );
      })
      // The drawing saved with the recording is shown instead.
      .catch((error) => console.error("Could not read the waveforms", error));
    return () => {
      isActive = false;
    };
  }, [id]);

  return waveforms;
}
