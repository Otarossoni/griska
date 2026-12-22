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
    startError: undefined as string | undefined,
    settings: undefined as Record<string, unknown> | undefined,
    dictated: [] as { id: string; text: string; isPinned: boolean; updatedAt: string }[],
    clipboard: "",
    modelDownload: null as unknown,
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
import { setLanguage } from "./i18n/i18n";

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
  sources: [{ kind: "microphone", deviceName: "Mic", isLost: false, isMuted: false }],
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
      return (state.settings ??= {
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
        confirmStop: false,
        pillMode: "busy",
        pillPosition: "bottom-right",
        opensRecording: true,
        notifiesRecording: true,
        shortcuts: false,
        recordShortcut: null,
        pauseShortcut: null,
        dictateShortcut: null,
        onboarded: true,
      });
    case "save_settings": {
      const wasOnboarding = state.settings?.onboarded === false;
      state.settings = structuredClone(input.settings) as Record<string, unknown>;
      if (wasOnboarding && state.settings.onboarded) emit("onboarding-closed");
      return null;
    }
    case "get_language":
      return state.settings?.language ?? "en";
    case "preview_title":
      return { title: "Recording Dec 21, 10:00", defaultPattern: "Recording {date}, {time}", date: "Dec 21", time: "10:00" };
    case "get_shortcuts":
      return {
        support: "app",
        keys: Object.fromEntries(["record", "pause", "dictate"].map((key) => [key, { label: null, problem: null }])),
      };
    case "get_startup":
      return false;
    case "start_dictation":
      emit("dictation-state", { status: "listening", sinceMs: Date.now() - 5_000, recordedMs: 0 });
      return null;
    case "finish_dictation":
      emit("dictation-state", { status: "idle" });
      emit("dictation-completed");
      return null;
    case "copy_text":
      state.clipboard = String(input.text);
      return null;
    case "list_dictated_texts":
      return structuredClone(state.dictated);
    case "save_dictated_text": {
      const entry = state.dictated.find(({ id }) => id === input.id);
      if (entry) entry.text = String(input.text);
      else state.dictated.unshift({ id: String(input.id), text: String(input.text), isPinned: false, updatedAt: new Date().toISOString() });
      return structuredClone(state.dictated);
    }
    case "pin_dictated_text":
      state.dictated = state.dictated.map((entry) => entry.id === input.id ? { ...entry, isPinned: Boolean(input.isPinned) } : entry);
      return structuredClone(state.dictated);
    case "delete_dictated_text":
      state.dictated = state.dictated.filter(({ id }) => id !== input.id);
      return structuredClone(state.dictated);
    case "clear_dictated_texts":
      state.dictated = state.dictated.filter(({ isPinned }) => isPinned);
      return structuredClone(state.dictated);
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
    case "get_model_download":
      return state.modelDownload;
    case "start_device_test":
      emit("device-test-state", true);
      return null;
    case "stop_device_test":
      emit("device-test-state", false);
      return null;
    case "is_model_installed":
    case "is_pill_supported":
      return true;
    case "get_waveforms":
    case "get_transcript":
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
/** The toasts in the corner. */
const notices = () => [...document.querySelectorAll("li[role=status], li[role=alert]")].map((n) => n.textContent);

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
  state.startError = undefined;
  state.settings = undefined;
  state.dictated = [];
  state.clipboard = "";
  state.modelDownload = null;
  container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
  await act(async () => root.render(<App />));
  await settle();
});

afterEach(async () => {
  await act(async () => root.unmount());
  setLanguage("en");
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

describe("playing from the library", () => {
  const playerCalls = () =>
    state.calls.filter(([command]) => command.startsWith("player_")).map(([command, args]) =>
      args === undefined ? command : [command, args],
    );
  const playing = (id: string | null, isPlaying = true) =>
    act(async () =>
      emit("player-state", { id, isPlaying, positionSeconds: 0, durationSeconds: 1, muted: [], volume: 1, trackVolumes: [], speed: 1 }),
    );

  beforeEach(async () => {
    state.recordings = [
      recording(),
      recording({ id: "r2", title: "Planning" }),
      recording({ id: "r3", title: "Broken", state: "failed" }),
    ];
    await act(async () => libraryChanged());
    await goTo("Recordings");
    state.calls = [];
  });

  it.each(["Grid", "List"])("plays, pauses and changes recordings in the %s", async (view) => {
    await click(button(view));
    await click(button("Play: Planning"));
    await playing("r2");
    await click(button("Pause: Planning"));
    await playing("r2", false);
    // Goes on from where it was.
    await click(button("Play: Planning"));
    await playing("r2");
    await click(button("Play: Sprint review"));

    expect(playerCalls()).toEqual([
      ["player_load", { id: "r2" }],
      "player_play",
      "player_pause",
      "player_play",
      ["player_load", { id: "r1" }],
      "player_play",
    ]);
    // Still in the library.
    expect(card("Planning")).toBeDefined();
    expect(button("Play: Broken")).toBeUndefined();
  });

  it("pauses when the search hides the recording, and stops when leaving", async () => {
    await click(button("Play: Planning"));
    await playing("r2");
    await typeInto(document.querySelector<HTMLInputElement>("input[type=search], header input, input")!, "Sprint");
    await settle();
    expect(card("Planning")).toBeUndefined();
    expect(playerCalls().at(-1)).toBe("player_pause");

    await goTo("Home");
    expect(playerCalls().at(-1)).toBe("player_close");
  });

  it("plays the recent ones from the home", async () => {
    await goTo("Home");
    state.calls = [];
    await click(button("Play: Planning"));
    await playing("r2");
    expect(button("Pause: Planning")).toBeDefined();
    expect(button("Play: Broken")).toBeUndefined();
    expect(playerCalls()).toEqual([["player_load", { id: "r2" }], "player_play"]);

    await goTo("Recordings");
    expect(playerCalls().at(-1)).toBe("player_close");
  });

  it("only keeps the button of the one that plays while selecting", async () => {
    await click(button("Play: Planning"));
    await playing("r2");
    await click(button("Select Sprint review"));
    expect(button("Pause: Planning")).toBeDefined();
    expect(button("Play: Sprint review")).toBeUndefined();
  });

  it("cannot play while recording", async () => {
    state.recorder = active();
    await act(async () => emit("recorder-state", state.recorder));
    await settle();
    expect(button("Play: Planning")?.disabled).toBe(true);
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
    state.settings = { ...saved(), confirmStop: true };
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

const saved = () => state.settings as Record<string, unknown>;
const calls = (command: string) => state.calls.filter(([name]) => name === command);
const textArea = () => document.querySelector<HTMLTextAreaElement>('textarea[aria-label="Dictated text"]');
const typeText = async (field: HTMLTextAreaElement, value: string) => {
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")!.set!.call(field, value);
    field.dispatchEvent(new Event("input", { bubbles: true }));
  });
};
const phrase = async (words: string) => {
  await act(async () => emit("dictation-text", words));
  await settle();
};

describe("a dictation", () => {
  beforeEach(() => goTo("Dictation"));

  it("writes each phrase, saves it at once and copies the text at the end", async () => {
    await click(button("Start dictation"));
    await phrase("Hello team.");
    // Not after a delay: the app may be quit right after, from the tray.
    expect(state.dictated.map(({ text }) => text)).toEqual(["Hello team."]);

    await phrase("See you tomorrow.");
    expect(textArea()?.value).toBe("Hello team. See you tomorrow.");

    await click(button("Finish"));
    expect(state.clipboard).toBe("Hello team. See you tomorrow.");
    expect(text()).toContain("Text copied");
  });

  it("saves a correction when the window loses the focus", async () => {
    await click(button("Start dictation"));
    await phrase("Meeting with Ana.");
    await click(button("Finish"));
    await typeText(textArea()!, "Meeting with Anna.");
    expect(state.dictated[0]?.text).toBe("Meeting with Ana.");

    await act(async () => window.dispatchEvent(new Event("blur")));
    await settle();
    expect(state.dictated[0]?.text).toBe("Meeting with Anna.");
  });

  it("keeps the previous text in the history when a new one starts", async () => {
    await click(button("Start dictation"));
    await phrase("First text.");
    await click(button("Finish"));
    await click(button("New dictation"));
    await phrase("Second text.");

    expect(textArea()?.value).toBe("Second text.");
    const history = document.querySelector('[aria-label="Dictation history"]');
    expect(history?.textContent).toContain("First text.");
    expect(history?.textContent).not.toContain("Second text.");
  });
});

describe("the settings", () => {
  const category = async (name: string) => {
    await click(
      [...document.querySelectorAll<HTMLButtonElement>('nav[aria-label="Categories"] button')].find(
        (element) => element.textContent === name,
      ),
    );
  };

  beforeEach(() => goTo("Settings"));

  it("opens from the tray, even over a recording", async () => {
    const categories = () => document.querySelector('nav[aria-label="Categories"]');
    state.recordings = [recording()];
    await act(async () => libraryChanged());
    await act(async () => emit("open-recording-requested", "r1"));
    expect(categories()).toBeNull();

    await act(async () => emit("open-settings-requested"));
    expect(categories()).not.toBeNull();
  });

  it("opens the storage from the sidebar, with the size of the recordings", async () => {
    const indicator = () => buttons().find((element) => element.title.startsWith("Storage:"));
    const current = () =>
      document.querySelector('nav[aria-label="Categories"] [aria-current="page"]')?.textContent;
    state.recordings = [recording(), recording({ id: "r2" })];
    await act(async () => libraryChanged());
    await settle();
    expect(indicator()?.textContent).toContain("Recordings1.91 MB");
    expect(indicator()?.textContent).toContain("Used465.7 GB");

    // From another category, from another screen and over a recording.
    expect(current()).toBe("General");
    await click(indicator());
    expect(current()).toBe("Storage");
    await goTo("Home");
    await click(indicator());
    expect(current()).toBe("Storage");
    await act(async () => emit("open-recording-requested", "r1"));
    await click(indicator());
    expect(current()).toBe("Storage");

    await goTo("Home");
    await goTo("Settings");
    expect(current()).toBe("General");
  });

  it("measures the disk again when the library changes", async () => {
    const reads = () => state.calls.filter(([command]) => command === "get_disk_usage").length;
    const before = reads();
    await act(async () => libraryChanged());
    await settle();
    expect(reads()).toBe(before + 1);
  });

  it("opens every category", async () => {
    for (const name of ["General", "Controls", "Audio", "Recording", "Storage", "Integrations", "About", "Licenses"]) {
      await category(name);
      expect(document.querySelector("h1, h2")).not.toBeNull();
      expect(text()).toContain(name);
    }
    expect(notices()).toEqual([]);
  });

  it("saves the format, which the next recordings use", async () => {
    await category("Recording");
    await click(button("WAV"));
    expect(saved().audioFormat).toBe("wav");
    expect(text()).toContain("no conversion when stopping");
  });

  it("changes the language of the whole app", async () => {
    const trigger = buttons().find((element) => element.getAttribute("aria-label")?.startsWith("Language:"));
    await act(async () => {
      trigger!.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, button: 0 }));
    });
    await settle();
    const option = [...document.querySelectorAll<HTMLElement>('[role="menuitemradio"]')].find((element) =>
      element.textContent?.includes("Português"),
    );
    await click(option);

    expect(saved().language).toBe("pt-BR");
    expect(text()).toContain("Gravações");
    expect(text()).toContain("Configurações");
  });

  it("turns the notifications off", async () => {
    await click(buttons().find((element) => element.getAttribute("aria-label") === "Notify about recordings"));
    expect(saved().notifiesRecording).toBe(false);
  });

  it("asks before the next recording stops, once turned on", async () => {
    await category("Recording");
    await click(button("Ask before stopping") ?? buttons().find((b) => b.getAttribute("role") === "switch" && b.getAttribute("aria-label")?.toLowerCase().includes("stop")));
    expect(saved().confirmStop).toBe(true);

    await goTo("Home");
    await click(button("Start recording"));
    await click(button("Stop recording"));
    expect(dialog()).not.toBeNull();
    expect(calls("stop_recording")).toHaveLength(0);
  });
});

describe("the welcome of a new installation", () => {
  const calls = (name: string) => state.calls.filter(([command]) => command === name);
  const levels = () =>
    [...document.querySelectorAll<HTMLElement>("[data-level]")].map((bar) => Number(bar.dataset.level));

  /** Opens the app again, as in a new installation. */
  async function open(settings: Record<string, unknown> = {}) {
    await act(async () => root.unmount());
    state.settings = { ...state.settings, captureSystem: true, onboarded: false, ...settings };
    state.calls = [];
    root = createRoot(container);
    await act(async () => root.render(<App />));
    await settle();
  }

  it("does not wait for the model, tests the devices and never comes back", async () => {
    state.modelDownload = { status: "downloading", progress: 0.42 };
    await open();
    expect(headings()).toEqual(["Welcome to Griska"]);
    expect(text()).toContain("You can already record while transcription downloads.");
    expect(document.querySelector("[role=progressbar]")?.getAttribute("aria-valuenow")).toBe("42");
    expect(button("Collapse sidebar")).toBeUndefined();
    expect(button("Maximize or restore")).toBeUndefined();
    expect(calls("start_device_test")).toEqual([]);

    await click(button("Continue"));
    expect(document.activeElement?.textContent).toBe("What do you want to record?");
    expect(calls("start_device_test")).toEqual([
      ["start_device_test", { microphoneId: "mic", systemId: "out" }],
    ]);
    await act(async () => emit("device-test-levels", { microphone: 0.1, system: 0 }));
    expect(levels()).toEqual([67, 0]);

    await click(button("Continue"));
    expect(calls("stop_device_test").length).toBeGreaterThan(0);
    expect(headings()).toEqual(["All set"]);
    expect(state.settings?.onboarded).toBe(false);

    await click(button("Start using Griska"));
    expect(state.settings?.onboarded).toBe(true);
    expect(button("Start recording")).toBeDefined();
    expect(button("Maximize or restore")).toBeDefined();
  });

  it("says when the model is ready and when there is no connection", async () => {
    await open();
    expect(text()).toContain("Record and transcribe meetings on your computer.");
    await act(async () => emit("model-download", { status: "offline", progress: 0.1 }));
    expect(text()).toContain("No connection. Trying again soon.");
    expect(button("Continue")?.disabled).toBe(false);
  });

  it("ends when a recording starts from elsewhere", async () => {
    await open();
    await act(async () => emit("recorder-state", active()));
    await settle();
    expect(state.settings?.onboarded).toBe(true);
    expect(button("Stop recording")).toBeDefined();
  });
});
