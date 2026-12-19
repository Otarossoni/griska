import { describe, expect, it } from "vitest";
import { formatDecibels } from "./loudness";

describe("formatDecibels", () => {
  it.each([
    [1, "0 dB"],
    [0.999, "0 dB"],
    [0.5, "−6 dB"],
    [0.1, "−20 dB"],
    [0.0001, "−∞ dB"],
    [0, "−∞ dB"],
  ])("shows a peak of %s as %s", (peak, text) => {
    expect(formatDecibels(peak)).toBe(text);
  });
});
