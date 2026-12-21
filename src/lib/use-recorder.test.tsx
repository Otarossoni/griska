import { act } from "react";
import { createRoot } from "react-dom/client";
import { beforeEach, describe, expect, it, vi } from "vitest";

const { invoke, handlers, onSaved } = vi.hoisted(() => ({
  invoke: vi.fn(),
  onSaved: vi.fn(),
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
  title: "Sprint",
  startedAtMs,
  recordedMs: 0,
  sinceMs: startedAtMs,
  sources: [],
  format: "wav",
  bytesPerSecond: 96_000,
});

const emit = (name: string, payload?: unknown) =>
  act(async () => handlers.get(name)?.({ payload }));

async function mount(mustConfirmStop: boolean, state = recording()) {
  invoke.mockImplementation(async (command: string) =>
    command === "get_recorder_state" ? state : undefined,
  );
  let hook!: ReturnType<typeof useRecorder>;
  function Probe() {
    hook = useRecorder(
      { microphone: source, system: source },
      mustConfirmStop,
      () => {},
      onSaved,
    );
    return null;
  }
  await act(async () => createRoot(document.createElement("div")).render(<Probe />));
  return () => hook;
}

const calls = (name: string) => invoke.mock.calls.filter(([command]) => command === name).length;
const stops = () => calls("stop_recording");

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  invoke.mockReset();
  onSaved.mockReset();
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

describe("a recording in progress", () => {
  it("is paused, resumed and named by Rust", async () => {
    const recorder = await mount(false);
    await act(async () => recorder().pause());
    await act(async () => recorder().resume());
    await act(async () => recorder().rename("Sprint 48"));
    expect(calls("pause_recording")).toBe(1);
    expect(calls("resume_recording")).toBe(1);
    expect(invoke).toHaveBeenCalledWith("name_recording", { title: "Sprint 48" });
  });
});

describe("a name typed just before stopping", () => {
  it("reaches Rust before the stop", async () => {
    let answerName!: () => void;
    const recorder = await mount(false);
    invoke.mockImplementation((command: string) =>
      command === "name_recording"
        ? new Promise<void>((resolve) => (answerName = resolve))
        : Promise.resolve(),
    );
    await act(async () => recorder().rename("Sprint 48"));
    await act(async () => recorder().stop());
    expect(stops()).toBe(0);

    await act(async () => answerName());
    expect(stops()).toBe(1);
  });
});

describe("discarding", () => {
  it("always asks first", async () => {
    const recorder = await mount(false);
    await act(async () => recorder().discard());
    expect(recorder().discardQuestion.isOpen).toBe(true);
    expect(recorder().stopQuestion.isOpen).toBe(false);
    await act(async () => recorder().discardQuestion.cancel());
    expect(calls("discard_recording")).toBe(0);

    await act(async () => recorder().discard());
    await act(async () => recorder().discardQuestion.confirm());
    expect(calls("discard_recording")).toBe(1);
    expect(stops()).toBe(0);
  });

  it("forgets the question when the recording ends by itself", async () => {
    const recorder = await mount(false);
    await act(async () => recorder().discard());
    await emit("recorder-state", { status: "idle" });
    await emit("recorder-state", recording());
    expect(recorder().discardQuestion.isOpen).toBe(false);
  });
});

describe("a saved recording", () => {
  it("says whether it was stopped in this window", async () => {
    const recorder = await mount(false);
    await act(async () => recorder().stop());
    await emit("recorder-state", { status: "idle" });
    await emit("recording-saved", ["1", 60]);
    expect(onSaved).toHaveBeenLastCalledWith({ id: "1", title: "Sprint", wasStoppedHere: true });
  });

  it("was stopped elsewhere when the tray or the pill stopped it", async () => {
    await mount(false);
    await emit("recorder-state", { status: "idle" });
    await emit("recording-saved", ["1", 60]);
    expect(onSaved).toHaveBeenLastCalledWith({ id: "1", title: "Sprint", wasStoppedHere: false });
  });

  it("keeps the name given during the recording", async () => {
    await mount(false);
    await emit("recorder-state", { ...recording(), title: "Sprint 48" });
    await emit("recorder-state", { status: "idle" });
    await emit("recording-saved", ["1", 60]);
    expect(onSaved).toHaveBeenLastCalledWith(expect.objectContaining({ title: "Sprint 48" }));
  });

  it("forgets a stop asked for the previous recording", async () => {
    const recorder = await mount(false);
    await act(async () => recorder().stop());
    await emit("recorder-state", { ...recording(), id: "2" });
    await emit("recording-saved", ["2", 60]);
    expect(onSaved).toHaveBeenLastCalledWith(expect.objectContaining({ wasStoppedHere: false }));
  });
});

it("turns one source off", async () => {
  const hook = await mount(false);
  await act(async () => hook().setMuted("microphone", true));
  expect(invoke).toHaveBeenCalledWith("mute_source", { kind: "microphone", muted: true });
});
