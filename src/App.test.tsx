import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Recording } from "@/lib/recording";
import type { RecorderState } from "@/lib/use-recorder";

type Handler = (event: { payload: unknown }) => void;

/** Rust, as the interface sees it: commands in, events out. */
const backend = vi.hoisted(() => {
  const handlers = new Map<string, Set<(event: { payload: unknown }) => void>>();
  const state = {
    recordings: [] as unknown[],
    recorder: { status: "idle" } as unknown,
    calls: [] as [string, unknown][],
    confirmStop: false,
    startError: undefined as string | undefined,
  };
  const emit = (name: string, payload?: unknown) => {
    for (const handler of handlers.get(name) ?? []) handler({ payload });
  };
  return { handlers, state, emit };
});

vi.mock("@tauri-apps/api/core", () => ({
  isTauri: () => true,
  invoke: async (command: string, args?: unknown) => invoke(command, args),
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: async (name: string, handler: Handler) => {
    const set = backend.handlers.get(name) ?? new Set();
    set.add(handler);
    backend.handlers.set(name, set);
    return () => set.delete(handler);
  },
}));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({ label: "main", isMaximized: async () => false, onResized: async () => () => {} }),
}));

import { App } from "./App";

const { state, emit } = backend;

const recording = (changes: Partial<Recording> = {}): Recording => ({
  id: "r1",
  title: "Sprint review",
  recordedAt: new Date().toISOString(),
  durationSeconds: 130,
  sizeBytes: 1_000_000,
  format: "flac",
  state: "ready",
  recovered: false,
  tracks: [{ kind: "microphone", deviceName: "Mic" }],
  warnings: [],
  waveform: [0.2, 0.8],
  transcription: "none",
  ...changes,
});

const active = (changes: Partial<Extract<RecorderState, { status: "recording" }>> = {}) => ({
  status: "recording",
  id: "new",
  title: "Weekly",
  startedAtMs: Date.now() - 10_000,
  recordedMs: 10_000,
  sinceMs: Date.now(),
  sources: [{ kind: "microphone", deviceName: "Mic", isLost: false }],
  format: "flac",
  bytesPerSecond: 96_000,
  ...changes,
});

const libraryChanged = () => emit("library-changed");

/** Ends the recording in progress as Rust does: idle first, then saved, then the library. */
function save(id: string, title: string) {
  state.recorder = { status: "idle" };
  emit("recorder-state", state.recorder);
  state.recordings = [recording({ id, title }), ...state.recordings];
  emit("recording-saved", [id, 10]);
  libraryChanged();
}

async function invoke(command: string, args?: unknown): Promise<unknown> {
  state.calls.push([command, args]);
  const input = (args ?? {}) as Record<string, unknown>;
  switch (command) {
    case "get_settings":
      return {
        audioFormat: "flac",
        transcription: "manual",
        tray: true,
        onClose: "tray",
        theme: "dark",
        language: "en",
        clock: "24h",
        microphoneId: null,
        systemId: null,
        captureSystem: false,
        titlePattern: "",
        confirmStop: state.confirmStop,
        pillMode: "busy",
        pillPosition: "bottom-right",
        opensRecording: true,
        shortcuts: false,
        recordShortcut: null,
        pauseShortcut: null,
        dictateShortcut: null,
        corrections: [],
      };
    case "get_language":
      return "en";
    case "get_clock":
      return "24h";
    case "list_audio_devices":
      return {
        inputs: [{ id: "mic", name: "Mic", isDefault: true }],
        outputs: [{ id: "out", name: "Speakers", isDefault: true }],
      };
    case "get_disk_usage":
      return { totalBytes: 1e12, availableBytes: 5e11 };
    case "list_recordings":
      return structuredClone(state.recordings);
    case "get_recorder_state":
      return state.recorder;
    case "get_dictation_state":
      return { status: "idle" };
    case "is_model_installed":
    case "is_pill_supported":
      return true;
    case "get_waveforms":
    case "get_transcript":
    case "list_dictated_texts":
      return [];
    case "start_recording":
      if (state.startError) throw state.startError;
      state.recorder = active();
      emit("recorder-state", state.recorder);
      return null;
    case "stop_recording":
      save("new", "Weekly");
      return null;
    case "discard_recording":
      state.recorder = { status: "idle" };
      emit("recorder-state", state.recorder);
      return null;
    case "rename_recording":
      state.recordings = (state.recordings as Recording[]).map((item) =>
        item.id === input.id ? { ...item, title: String(input.title) } : item,
      );
      libraryChanged();
      return null;
    case "delete_recordings":
      state.recordings = (state.recordings as Recording[]).filter(
        (item) => !(input.ids as string[]).includes(item.id),
      );
      libraryChanged();
      return null;
    default:
      return null;
  }
}

let root: Root;
let container: HTMLElement;

const flush = () => act(async () => new Promise((resolve) => setTimeout(resolve, 0)));
const settle = async () => {
  for (let i = 0; i < 3; i += 1) await flush();
};
const text = () => document.body.textContent ?? "";
const buttons = () => [...document.querySelectorAll<HTMLButtonElement>("button")];
const button = (label: string) =>
  buttons().find(
    (element) =>
      element.textContent?.trim() === label || element.getAttribute("aria-label") === label,
  );
const click = async (element: HTMLElement | undefined) => {
  if (!element) throw new Error("Nothing to click");
  await act(async () => element.click());
  await settle();
};
const press = async (key: string, target: EventTarget = document.activeElement ?? document.body) => {
  await act(async () => {
    target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
  });
  await settle();
};
const typeInto = async (field: HTMLInputElement, value: string) => {
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(field, value);
    field.dispatchEvent(new Event("input", { bubbles: true }));
  });
};
const headings = () => [...document.querySelectorAll("h2")].map((h) => h.textContent ?? "");
const dialog = () => document.querySelector('[role="dialog"], [role="alertdialog"]');
const goTo = (screen: string) =>
  click(buttons().find((element) => element.textContent?.trim().startsWith(screen)));
const card = (title: string) =>
  [...document.querySelectorAll<HTMLElement>("[data-recording-id] button")].find(
    (element) => element.querySelector("h3")?.textContent === title,
  );
const notices = () => [...document.querySelectorAll('[role="status"], [role="alert"]')].map((n) => n.textContent);

beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  for (const name of ["ResizeObserver", "IntersectionObserver"]) {
    vi.stubGlobal(
      name,
      class {
        observe() {}
        unobserve() {}
        disconnect() {}
      },
    );
  }
  vi.spyOn(Element.prototype, "scrollIntoView").mockImplementation(() => {});
  backend.handlers.clear();
  state.recordings = [recording()];
  state.recorder = { status: "idle" };
  state.calls = [];
  state.confirmStop = false;
  state.startError = undefined;
  container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
  await act(async () => root.render(<App />));
  await settle();
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

describe("a recording", () => {
  it("shows its format and size, and opens with a notice when stopped in the window", async () => {
    await click(button("Start recording"));
    expect(text()).toContain("FLAC ·");
    expect(text()).toMatch(/FLAC · [\d.,]+ (KB|MB)/);

    await click(button("Stop recording"));
    expect(text()).toContain("“Weekly” was saved.");
    // The screen of the recording, with its name.
    expect(headings()).toContain("Weekly");
  });

  it("only says that it was saved when stopped elsewhere", async () => {
    await click(button("Start recording"));
    await act(async () => save("new", "Weekly"));
    await settle();

    expect(text()).toContain("“Weekly” was saved.");
    expect(button("Start recording")).toBeDefined();
  });

  it("says nothing when discarded", async () => {
    await click(button("Start recording"));
    await click(button("Discard recording"));
    await click(buttons().filter((element) => element.textContent?.includes("Discard")).at(-1));

    expect(text()).not.toContain("was saved");
    expect(button("Start recording")).toBeDefined();
  });

  it("opens from the other screens too", async () => {
    await click(button("Start recording"));
    await goTo("Recordings");
    await click(button("Stop recording") ?? buttons().find((b) => b.textContent?.includes("Stop")));

    expect(headings()).toContain("Weekly");
  });
});

describe("the keys of the library", () => {
  beforeEach(async () => {
    state.recordings = [recording(), recording({ id: "r2", title: "Planning" })];
    libraryChanged();
    await goTo("Recordings");
  });

  it("renames the recording with the focus", async () => {
    card("Planning")!.focus();
    await press("F2");
    const field = dialog()?.querySelector("input");
    expect(field?.value).toBe("Planning");

    await typeInto(field!, "Planning 2027");
    await act(async () => field!.form!.requestSubmit());
    await settle();
    expect(card("Planning 2027")).toBeDefined();
    expect(dialog()).toBeNull();
  });

  it("deletes the recording with the focus, after asking", async () => {
    card("Planning")!.focus();
    await press("Delete");
    expect(dialog()?.textContent).toContain("Delete this recording?");

    await click(
      [...dialog()!.querySelectorAll("button")].find((element) => element.textContent === "Delete"),
    );
    expect(card("Planning")).toBeUndefined();
    expect(card("Sprint review")).toBeDefined();
  });

  it("deletes the selection", async () => {
    await click(button("Select Planning"));
    await click(button("Select Sprint review"));
    await press("Delete", document.body);
    expect(dialog()?.textContent).toContain("Delete 2 recordings?");

    await click(
      [...dialog()!.querySelectorAll("button")].find((element) => element.textContent === "Delete"),
    );
    expect(state.recordings).toHaveLength(0);
  });

  it("leaves the keys to the search", async () => {
    const search = document.querySelector<HTMLInputElement>("input[type=search], header input");
    search!.focus();
    await press("Delete");
    expect(dialog()).toBeNull();
  });
});

describe("the keys of a recording", () => {
  beforeEach(async () => {
    await goTo("Recordings");
    await click(card("Sprint review"));
  });

  it("renames in place with F2", async () => {
    await press("F2", document.body);
    const field = document.querySelector<HTMLInputElement>('input[aria-label="Recording name"]');
    expect(field?.value).toBe("Sprint review");

    await typeInto(field!, "Sprint 48");
    await press("Enter", field!);
    expect(headings()).toContain("Sprint 48");
    // The name does not open again after it changed.
    expect(document.querySelector('input[aria-label="Recording name"]')).toBeNull();
  });

  it("deletes with Del and goes back to the library", async () => {
    await press("Delete", document.body);
    await click(
      [...dialog()!.querySelectorAll("button")].find((element) => element.textContent === "Delete"),
    );

    expect(state.recordings).toHaveLength(0);
    expect(headings()).not.toContain("Sprint review");
    expect(notices().join(" ")).not.toMatch(/error/i);
  });
});

describe("less common paths", () => {
  it("opens the recording after the stop is confirmed", async () => {
    state.confirmStop = true;
    await act(async () => root.render(<App key="again" />));
    await settle();
    await click(button("Start recording"));
    await click(button("Stop recording"));
    expect(dialog()).not.toBeNull();

    const confirm = [...dialog()!.querySelectorAll("button")].at(-1);
    await click(confirm);
    expect(headings()).toContain("Weekly");
    expect(text()).toContain("“Weekly” was saved.");
  });

  it("says why a recording did not start", async () => {
    state.startError = "No device could be opened.";
    await click(button("Start recording"));

    expect(text()).toContain("No device could be opened.");
    expect(button("Start recording")?.disabled).toBe(false);
  });

  it("leaves a recording deleted elsewhere", async () => {
    await goTo("Recordings");
    await click(card("Sprint review"));
    expect(headings()).toContain("Sprint review");

    state.recordings = [];
    await act(async () => libraryChanged());
    await settle();
    expect(headings()).not.toContain("Sprint review");
  });

  it("deletes only the selected recordings that the search shows", async () => {
    state.recordings = [recording(), recording({ id: "r2", title: "Planning" })];
    libraryChanged();
    await goTo("Recordings");
    await click(button("Select Planning"));
    await click(button("Select Sprint review"));
    const search = document.querySelector<HTMLInputElement>("header input, input[type=search]")!;
    await typeInto(search, "plan");
    await settle();
    search.blur();
    await press("Delete", document.body);

    expect(dialog()?.textContent).toContain("Delete this recording?");
    await click([...dialog()!.querySelectorAll("button")].find((b) => b.textContent === "Delete"));
    expect((state.recordings as Recording[]).map(({ title }) => title)).toEqual(["Sprint review"]);
  });
});
