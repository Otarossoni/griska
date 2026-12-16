import type { AudioSource, AudioSources } from "./use-audio-sources";

export type Readiness = {
  isComplete: boolean;
  title: string;
  detail: string;
  /** Completed by the word "gravar" in the hero. */
  headline: string;
};

// Loading takes a few milliseconds; assuming success avoids flashing a warning.
const isUsable = (source: AudioSource) => source.isLoading || source.selected !== undefined;

/** Texts about what can be recorded with the devices available now. */
export function describeReadiness({ microphone, system }: AudioSources): Readiness {
  const hasMicrophone = isUsable(microphone);
  const hasSystem = isUsable(system);

  if (hasMicrophone && hasSystem) {
    return {
      isComplete: true,
      title: "Pronto para gravar",
      detail: "Microfone e sistema prontos",
      headline: "Microfone e sistema, prontos para",
    };
  }
  if (hasSystem) {
    return {
      isComplete: false,
      title: "Microfone indisponível",
      detail: "Só o áudio do sistema",
      headline: "Só o áudio do sistema, pronto para",
    };
  }
  if (hasMicrophone) {
    return {
      isComplete: false,
      title: "Sistema indisponível",
      detail: "Só o microfone",
      headline: "Só o microfone, pronto para",
    };
  }
  return {
    isComplete: false,
    title: "Sem dispositivos",
    detail: "Nenhum áudio disponível",
    headline: "Conecte um dispositivo para",
  };
}
