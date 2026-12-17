import { LEVEL_COUNT } from "@/lib/loudness";
import { Waveform } from "./Waveform";

type LiveWaveProps = {
  /** Latest levels, from 0 to 1. */
  levels: number[];
  className?: string;
};

/** The last seconds of a sound, coming in from the right. */
export function LiveWave({ levels, className }: LiveWaveProps) {
  const silence = Array<number>(LEVEL_COUNT - levels.length).fill(0);
  return <Waveform levels={[...silence, ...levels]} className={className} />;
}
