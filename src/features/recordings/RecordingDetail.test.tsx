import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true, invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));

import type { Recording } from "@/lib/recording";
import { RecordingDetail } from "./RecordingDetail";

const lines = [
  { kind: "microphone", start: 2, end: 4, text: "Bom dia, vamos à reunião." },
  { kind: "system", start: 65, end: 70, text: "A Reuniao de terça… foi remarcada." },
];

const recording = (changes: Partial<Recording> = {}): Recording => ({
  id: "a",
  title: "Pauta",
  recordedAt: "2026-12-21T14:30:00-03:00",
  durationSeconds: 130,
  sizeBytes: 1000,
  format: "flac",
  state: "ready",
  recovered: false,
  tracks: [
    { kind: "microphone", deviceName: "Mic" },
    { kind: "system", deviceName: "Speakers" },
  ],
  warnings: [],
  waveform: [0.2, 0.8],
  transcription: "done",
  ...changes,
});

let root: Root;
let container: HTMLElement;
const onError = vi.fn();

async function show(changes: Partial<Recording> = {}) {
  await act(async () =>
    root.render(
      <RecordingDetail
        recording={recording(changes)}
        isPlayerLocked={false}
        onBack={() => {}}
        onError={onError}
      />,
    ),
  );
}

const tab = (name: string) =>
  [...container.querySelectorAll<HTMLElement>('[role="tab"]')].find(
    (element) => element.textContent === name,
  );
const searchField = () =>
  container.querySelector<HTMLInputElement>('input[aria-label="Search the transcript"]');
const type = (text: string) =>
  act(async () => {
    const field = searchField()!;
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(field, text);
    field.dispatchEvent(new Event("input", { bubbles: true }));
  });
const pressFind = () =>
  act(async () => {
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "f", ctrlKey: true, cancelable: true }));
    await new Promise((resolve) => requestAnimationFrame(resolve));
  });
/** Radix tabs change on mouse down. */
const choose = (element: HTMLElement) =>
  act(async () => {
    element.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, button: 0 }));
  });

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
  vi.spyOn(Element.prototype, "scrollIntoView").mockImplementation(() => {});
  invoke.mockReset().mockImplementation(async (command: string) => {
    if (command === "get_transcript") return lines;
    if (command === "get_waveforms") return [];
    return null;
  });
  onError.mockReset();
  container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

it("opens on the transcript tab, with the search and the export", async () => {
  await show();

  expect(tab("Transcript")?.getAttribute("aria-selected")).toBe("true");
  expect(tab("Audio")).toBeDefined();
  expect(searchField()).not.toBeNull();
  expect(container.textContent).toContain("Bom dia, vamos à reunião.");
  expect(container.querySelector('button[aria-label="Export"]')).not.toBeNull();
  expect(onError).not.toHaveBeenCalled();
});

it("keeps the screen as it was without a transcript", async () => {
  await show({ transcription: "none" });

  expect(container.querySelector('[role="tablist"]')).toBeNull();
  expect(searchField()).toBeNull();
  expect(container.textContent).toContain("Mic");
});

it("shows the tracks on the audio tab, without the search", async () => {
  await show();
  await choose(tab("Audio")!);

  expect(tab("Audio")?.getAttribute("aria-selected")).toBe("true");
  expect(container.textContent).toContain("Mic");
  expect(searchField()).toBeNull();
  expect(container.textContent).not.toContain("Bom dia");
});

it("finds a term without accents, and moves between the hits", async () => {
  await show();
  await type("reuniao");

  const marks = () => [...container.querySelectorAll("mark")];
  expect(marks().map((mark) => mark.textContent)).toEqual(["reunião", "Reuniao"]);
  expect(container.textContent).toContain("1 of 2");
  expect(marks()[0]!.getAttribute("aria-current")).toBe("true");

  await act(async () =>
    container.querySelector<HTMLButtonElement>('button[aria-label="Next result"]')!.click(),
  );
  expect(container.textContent).toContain("2 of 2");
  expect(marks()[1]!.getAttribute("aria-current")).toBe("true");
});

it("finds an ellipsis once", async () => {
  await show();
  await type(".");

  expect(container.textContent).toContain("1 of 3");
  expect(container.textContent).toContain("A Reuniao de terça… foi remarcada.");
});

it("says when nothing is found", async () => {
  await show();
  await type("orçamento");

  expect(container.querySelectorAll("mark")).toHaveLength(0);
  expect(container.textContent).toContain("No results");
});

it("opens the search with Ctrl+F, also from the audio tab", async () => {
  await show();
  await choose(tab("Audio")!);
  await pressFind();

  expect(tab("Transcript")?.getAttribute("aria-selected")).toBe("true");
  expect(document.activeElement).toBe(searchField());
});

it("leaves Ctrl+F alone without a transcript", async () => {
  await show({ transcription: "none" });
  const event = new KeyboardEvent("keydown", { key: "f", ctrlKey: true, cancelable: true });
  await act(async () => window.dispatchEvent(event));

  expect(event.defaultPrevented).toBe(false);
});

it("exports the transcript as Markdown and as text", async () => {
  await show();
  for (const [label, format] of [
    ["Markdown (.md)", "markdown"],
    ["Text (.txt)", "text"],
  ]) {
    await act(async () => {
      container
        .querySelector('button[aria-label="Export"]')!
        .dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
    });
    const item = [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find(
      (element) => element.textContent === label,
    )!;
    await act(async () => item.click());
    expect(invoke).toHaveBeenCalledWith("save_transcript", { id: "a", format });
  }
});

it("plays from a line that was found", async () => {
  await show();
  await type("terça");
  await act(async () => container.querySelector("mark")!.click());

  expect(invoke).toHaveBeenCalledWith("player_seek", { seconds: 65 });
});

it("leaves Ctrl+F to an open dialog", async () => {
  await show();
  await choose(tab("Audio")!);
  document.body.appendChild(document.createElement("div")).setAttribute("role", "dialog");
  const event = new KeyboardEvent("keydown", { key: "f", ctrlKey: true, cancelable: true });
  await act(async () => window.dispatchEvent(event));

  expect(event.defaultPrevented).toBe(false);
  expect(tab("Audio")?.getAttribute("aria-selected")).toBe("true");
});

it("offers no audio tab when the recording failed", async () => {
  await show({ state: "failed" });

  expect(tab("Transcript")).toBeDefined();
  expect(tab("Audio")).toBeUndefined();
});

const press = (key: string, target: EventTarget = document.body) =>
  act(async () => {
    target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
  });
const nameField = () => container.querySelector<HTMLInputElement>('input[aria-label="Recording name"]');
const deleteQuestion = () => document.querySelector('[role="alertdialog"]');

it("edits the name with F2", async () => {
  await show();
  await press("F2");

  expect(nameField()?.value).toBe("Pauta");
});

it("asks before deleting with Del", async () => {
  await show();
  await press("Delete");

  expect(deleteQuestion()?.textContent).toContain("Delete this recording?");
});

it("leaves Del to the search field", async () => {
  await show();
  await press("Delete", searchField()!);

  expect(deleteQuestion()).toBeNull();
});

it("does not delete a recording being saved", async () => {
  await show({ state: "converting" });
  await press("Delete");

  expect(deleteQuestion()).toBeNull();
});
