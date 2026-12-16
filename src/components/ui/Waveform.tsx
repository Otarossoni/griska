import { memo } from "react";

type WaveformProps = {
  /** Normalized amplitudes, from 0 to 1. */
  levels: number[];
  strokeWidth?: number;
  className?: string;
};

const WIDTH = 200;
const HEIGHT = 40;
const CENTER = HEIGHT / 2;
const MIN_AMPLITUDE = 0.7;

function buildPath(levels: number[]): string {
  const step = WIDTH / levels.length;

  return levels
    .map((level, index) => {
      const x = (index + 0.5) * step;
      const amplitude = Math.max(MIN_AMPLITUDE, level * (CENTER - 1));
      return `M${x.toFixed(1)} ${(CENTER - amplitude).toFixed(1)}V${(CENTER + amplitude).toFixed(1)}`;
    })
    .join("");
}

/**
 * Static waveform. Stretches to its box and takes the current text color. Only drawn again
 * when its levels change, because the player updates the screen many times per second.
 */
export const Waveform = memo(function Waveform({
  levels,
  strokeWidth = 3,
  className,
}: WaveformProps) {
  return (
    <svg
      viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
      preserveAspectRatio="none"
      aria-hidden="true"
      className={className}
    >
      <path
        d={buildPath(levels)}
        fill="none"
        stroke="currentColor"
        strokeWidth={strokeWidth}
        strokeLinecap="round"
        vectorEffect="non-scaling-stroke"
      />
    </svg>
  );
});
