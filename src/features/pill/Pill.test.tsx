import { act } from "react";
import { createRoot } from "react-dom/client";
import { beforeEach, expect, it, vi } from "vitest";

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

import { Pill } from "./Pill";

const answers: Record<string, unknown> = {
  get_settings: { pillPosition: "bottom-left", pillMode: "always", theme: "dark", language: "en" },
  is_pointer_on_pill: false,
  get_dictation_state: { status: "idle" },
  get_recorder_state: {
    status: "recording",
    id: "1",
    title: "Sprint",
    startedAtMs: 0,
    recordedMs: 0,
    sinceMs: null,
    sources: [{ kind: "microphone", deviceName: "Mic", isLost: false, isMuted: true }],
    format: "wav",
    bytesPerSecond: 96_000,
  },
};

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      disconnect() {}
    },
  );
  invoke.mockReset();
  invoke.mockImplementation(async (command: string) => answers[command]);
});

it("tells that a source is off, except next to its button, which would move under the pointer", async () => {
  const container = document.createElement("div");
  await act(async () => createRoot(container).render(<Pill />));
  expect(container.textContent).toContain("Microphone: Off");

  const enter = new MouseEvent("pointerover", { bubbles: true });
  await act(async () => {
    handlers.get("pill-pointer")?.({ payload: true });
    container.querySelector("main > div")?.dispatchEvent(enter);
  });
  expect(container.textContent).not.toContain("Microphone: Off");

  const button = container.querySelector<HTMLButtonElement>(
    'button[aria-label="Turn on Microphone"]',
  );
  await act(async () => button?.click());
  expect(invoke).toHaveBeenCalledWith("mute_source", { kind: "microphone", muted: false });
});
