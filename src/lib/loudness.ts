const SILENCE_DB = -60;

/**
 * Turns a peak into how loud it seems, both from 0 to 1. Loudness is perceived in decibels, so a
 * linear meter would barely move with speech.
 */
export function toLoudness(peak: number): number {
  const decibels = 20 * Math.log10(Math.max(peak, 1e-6));
  return Math.max(0, Math.min(1, 1 - decibels / SILENCE_DB));
}
