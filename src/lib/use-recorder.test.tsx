import { act } from "react";
import { createRoot } from "react-dom/client";
import { beforeEach, describe, expect, it, vi } from "vitest";

const { invoke, handlers } = vi.hoisted(() => ({
  invoke: vi.fn(),
  handlers: new Map<string, (event: { payload: unknown }) => void>(),
}));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true, invoke }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: async (name: string, handler: (event: { payload: unknown }) => void) => {
    handlers.set(name, handler);
    return () => {};
  },
}));

import { audioSource } from "./use-audio-sources";
import { useRecorder, type RecorderState } from "./use-recorder";

const source = audioSource([{ id: "mic", name: "Mic", isDefault: true }], {
  chosenId: null,
  choose: () => {},
});

const recording = (startedAtMs = 0): RecorderState => ({
  status: "recording",
  id: "1",
  startedAtMs,
  sources: [],
});

const emit = (name: string, payload?: unknown) =>
  act(async () => handlers.get(name)?.({ payload }));

async function mount(mustConfirmStop: boolean, state = recording()) {
  invoke.mockImplementation(async (command: string) =>
    command === "get_recorder_state" ? state : undefined,
  );
  let hook!: ReturnType<typeof useRecorder>;
  function Probe() {
    hook = useRecorder({ microphone: source, system: source }, mustConfirmStop, () => {});
    return null;
  }
  await act(async () => createRoot(document.createElement("div")).render(<Probe />));
  return () => hook;
}

const stops = () => invoke.mock.calls.filter(([command]) => command === "stop_recording").length;

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  invoke.mockReset();
  handlers.clear();
});

describe("stopping", () => {
  it("is immediate by default", async () => {
    const recorder = await mount(false);
    await act(async () => recorder().stop());
    expect(stops()).toBe(1);
    expect(recorder().stopQuestion.isOpen).toBe(false);
  });

  it("waits for the answer when the user chose so", async () => {
    const recorder = await mount(true);
    await act(async () => recorder().stop());
    expect(recorder().stopQuestion.isOpen).toBe(true);
    await act(async () => recorder().stopQuestion.cancel());
    expect(recorder().stopQuestion.isOpen).toBe(false);
    expect(stops()).toBe(0);

    await act(async () => recorder().stop());
    await act(async () => recorder().stopQuestion.confirm());
    expect(stops()).toBe(1);
  });

  it("asks when the tray requests it, but only during a recording", async () => {
    const recorder = await mount(true);
    await emit("stop-requested");
    expect(recorder().stopQuestion.isOpen).toBe(true);

    await emit("recorder-state", { status: "idle" });
    await emit("stop-requested");
    expect(recorder().stopQuestion.isOpen).toBe(false);
  });

  it("forgets the question when the recording ends by itself", async () => {
    const recorder = await mount(true);
    await act(async () => recorder().stop());
    await emit("recorder-state", { status: "idle" });
    await emit("recorder-state", recording());
    expect(recorder().stopQuestion.isOpen).toBe(false);
  });

  it("does not ask on the second click of the one that started it", async () => {
    const recorder = await mount(true, recording(Date.now()));
    await act(async () => recorder().stop());
    expect(recorder().stopQuestion.isOpen).toBe(false);
  });
});
