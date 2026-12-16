export type CoverTone = "blue" | "green" | "amber";

export type Recording = {
  id: string;
  name: string;
  /** ISO 8601 date and time. */
  recordedAt: string;
  durationSeconds: number;
  sizeBytes: number;
  format: string;
  /** Whether microphone and system audio were kept as separate tracks. */
  hasSplitTracks: boolean;
  tone: CoverTone;
  /** Normalized amplitudes, from 0 to 1. */
  waveform: number[];
};

/**
 * Temporary: a single fictional recording, until recording and storage exist.
 * Its data matches the generated file in mocks/reuniao-de-exemplo.wav.
 */
export const recordings: Recording[] = [
  {
    id: "mock-1",
    name: "Reunião de exemplo",
    recordedAt: "2026-12-16T12:30:00",
    durationSeconds: 15,
    sizeBytes: 480044,
    format: "WAV",
    hasSplitTracks: false,
    tone: "blue",
    waveform: [
      0.68, 0.42, 0.24, 0.06, 0.67, 0.75, 0.5, 0.41, 0.63, 0.79, 0.39, 0.77, 0.37, 0.08, 0.43, 0.73, 0.35,
      0.06, 0.25, 0.49, 0.48, 0.72, 0.06, 0.47, 0.71, 0.22, 0.77, 0.18, 0.29, 0.38, 0.95, 0.06, 0.06, 0.32,
    ],
  },
];
