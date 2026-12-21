import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { ActiveRecording } from "@/lib/use-recorder";
import { RecordingSize } from "./Hero";

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.useFakeTimers({ now: 100_000 });
});
afterEach(() => vi.useRealTimers());

const recording = (
  format: ActiveRecording["format"],
  recordedMs: number,
  sinceMs: number | null,
): ActiveRecording => ({
  status: "recording",
  id: "1",
  title: "Sprint",
  startedAtMs: 0,
  recordedMs,
  sinceMs,
  sources: [],
  format,
  bytesPerSecond: 1024,
});

async function show(state: ActiveRecording) {
  const container = document.createElement("div");
  await act(async () => createRoot(container).render(<RecordingSize recording={state} />));
  return container;
}

it("grows with the time recorded", async () => {
  const container = await show(recording("wav", 1_000, 100_000));
  expect(container.textContent).toContain("WAV · 1 KB");

  await act(async () => vi.advanceTimersByTime(1_000));
  expect(container.textContent).toContain("WAV · 2 KB");
});

it("stays still while paused", async () => {
  const container = await show(recording("flac", 3_000, null));
  await act(async () => vi.advanceTimersByTime(5_000));
  expect(container.textContent).toContain("FLAC · 3 KB");
});

it("says that a FLAC file gets smaller at the end", async () => {
  const container = await show(recording("flac", 0, null));
  expect(container.querySelector("[title]")?.getAttribute("title")).toMatch(/FLAC/);
});
