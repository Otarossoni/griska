import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { ActiveRecording } from "@/lib/use-recorder";
import { RecordingClock } from "./RecordingClock";

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.useFakeTimers({ now: 100_000 });
});
afterEach(() => vi.useRealTimers());

const recording = (recordedMs: number, sinceMs: number | null): ActiveRecording => ({
  status: "recording",
  id: "1",
  title: "Sprint",
  startedAtMs: 0,
  recordedMs,
  sinceMs,
  sources: [],
  format: "wav",
  bytesPerSecond: 96_000,
});

it("leaves the pauses out", async () => {
  const container = document.createElement("div");
  const root = createRoot(container);
  const show = (state: ActiveRecording) =>
    act(async () => root.render(<RecordingClock recording={state} />));
  const wait = (ms: number) => act(async () => vi.advanceTimersByTime(ms));

  await show(recording(0, 100_000));
  await wait(5_000);
  expect(container.textContent).toBe("0:05");

  await show(recording(5_000, null));
  await wait(60_000);
  expect(container.textContent).toBe("0:05");

  await show(recording(5_000, 165_000));
  await wait(3_000);
  expect(container.textContent).toBe("0:08");
});
