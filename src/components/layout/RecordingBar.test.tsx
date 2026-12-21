import { act } from "react";
import { createRoot } from "react-dom/client";
import { beforeEach, expect, it, vi } from "vitest";
import type { ActiveRecording, Recorder, SourceStatus } from "@/lib/use-recorder";
import { RecordingBar } from "./RecordingBar";

const setMuted = vi.fn();

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  setMuted.mockReset();
});

async function show(changes: Partial<SourceStatus>) {
  const recording: ActiveRecording = {
    status: "recording",
    id: "1",
    title: "Sprint",
    startedAtMs: 0,
    recordedMs: 0,
    sinceMs: null,
    sources: [
      { kind: "microphone", deviceName: "Mic", isLost: false, isMuted: false, ...changes },
    ],
    format: "wav",
    bytesPerSecond: 96_000,
  };
  const recorder = { setMuted } as unknown as Recorder;
  const container = document.createElement("div");
  await act(async () =>
    createRoot(container).render(<RecordingBar recording={recording} recorder={recorder} />),
  );
  const button = (label: string) =>
    container.querySelector<HTMLButtonElement>(`button[aria-label="${label}"]`);
  return { container, button };
}

it("turns a source off", async () => {
  const { container, button } = await show({});
  expect(container.textContent).not.toContain("Off");

  await act(async () => button("Turn off Microphone")?.click());
  expect(setMuted).toHaveBeenCalledWith("microphone", true);
});

it("tells that a source is off, and turns it on", async () => {
  const { container, button } = await show({ isMuted: true });
  expect(container.textContent).toContain("Off");

  await act(async () => button("Turn on Microphone")?.click());
  expect(setMuted).toHaveBeenCalledWith("microphone", false);
});

it("has no button for a source that was lost, even if it was off", async () => {
  const { container, button } = await show({ isMuted: true, isLost: true });
  expect(container.textContent).toContain("Disconnected");
  expect(button("Turn on Microphone")).toBeNull();
  expect(button("Turn off Microphone")).toBeNull();
});
