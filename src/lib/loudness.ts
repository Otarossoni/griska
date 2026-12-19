const SILENCE_DB = -60;

/** How many levels a live wave keeps. At 10 per second, the last 9 seconds. */
export const LEVEL_COUNT = 90;

/**
 * Turns a peak into how loud it seems, both from 0 to 1. Loudness is perceived in decibels, so a
 * linear meter would barely move with speech.
 */
export function toLoudness(peak: number): number {
  const decibels = 20 * Math.log10(Math.max(peak, 1e-6));
  return Math.max(0, Math.min(1, 1 - decibels / SILENCE_DB));
}

/** Adds a peak to the levels of a live wave, and drops the oldest ones. */
export function addPeak(levels: number[], peak: number): number[] {
  return [...levels, toLoudness(peak)].slice(-LEVEL_COUNT);
}

/** A peak in decibels, from the loudest at 0 down to silence. */
export function formatDecibels(peak: number): string {
  const decibels = Math.min(0, Math.round(20 * Math.log10(Math.max(peak, 1e-6))));
  if (decibels <= SILENCE_DB) return "−∞ dB";
  return decibels === 0 ? "0 dB" : `−${-decibels} dB`;
}
