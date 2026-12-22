import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

const { invoke, listeners } = vi.hoisted(() => ({
  invoke: vi.fn(),
  listeners: new Map<string, (event: { payload: unknown }) => void>(),
}));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true, invoke }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: async (name: string, handler: (event: { payload: unknown }) => void) => {
    listeners.set(name, handler);
    return () => {};
  },
}));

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
const onOpenIntegrations = vi.fn();

async function show(
  changes: Partial<Recording> = {},
  obsidianVault: string | null = null,
  summaryProvider: "openai" | null = null,
) {
  await act(async () =>
    root.render(
      <RecordingDetail
        recording={recording(changes)}
        isPlayerLocked={false}
        obsidianVault={obsidianVault}
        summaryProvider={summaryProvider}
        onOpenIntegrations={onOpenIntegrations}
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

const sent = { state: "sent", vault: "/v", note: "Griska/Pauta.md" } as const;
const withText = (selector: string, text: string) =>
  [...document.querySelectorAll<HTMLElement>(selector)].find(
    (element) => element.textContent === text,
  );
const clickButton = (text: string) => act(async () => withText("button", text)!.click());
const answer = (command: string, ...results: unknown[]) => {
  const usual = invoke.getMockImplementation();
  invoke.mockImplementation(async (name: string, args: unknown) =>
    name === command ? results.shift() : usual?.(name, args),
  );
};
const sends = () => invoke.mock.calls.filter(([name]) => name === "send_to_obsidian");

it("says nothing about Obsidian when it is not connected", async () => {
  await show({ obsidian: sent });

  expect(container.textContent).not.toContain("Obsidian");
});

it("sends the recording to Obsidian", async () => {
  answer("send_to_obsidian", { status: "sent" });
  await show({}, "/v");

  await clickButton("Send to Obsidian");

  expect(sends()).toEqual([["send_to_obsidian", { id: "a", kind: "transcript", replace: false }]]);
  expect(onError).toHaveBeenCalledWith("Note saved in Obsidian.", "success");
});

it("asks before replacing a note", async () => {
  answer(
    "send_to_obsidian",
    { status: "exists", renames: false },
    { status: "exists", renames: true },
    { status: "sent" },
  );
  await show({}, "/v");

  await clickButton("Send to Obsidian");
  expect(document.querySelector("[role=alertdialog]")!.textContent).not.toContain("links");
  await clickButton("Cancel");
  expect(sends()).toHaveLength(1);

  await clickButton("Send to Obsidian");
  expect(document.querySelector("[role=alertdialog]")!.textContent).toContain("links");
  await clickButton("Replace");
  expect(sends()[2]).toEqual(["send_to_obsidian", { id: "a", kind: "transcript", replace: true }]);
  expect(document.querySelector("[role=alertdialog]")).toBeNull();
});

it("opens the note, and offers to send it again", async () => {
  answer("open_in_obsidian", true);
  answer("send_to_obsidian", { status: "exists", renames: false });
  await show({ obsidian: sent }, "/v");

  await clickButton("Open in Obsidian");
  expect(invoke).toHaveBeenCalledWith("open_in_obsidian", { id: "a", kind: "transcript" });
  expect(document.querySelector("[role=alertdialog]")).toBeNull();

  await act(async () => {
    container
      .querySelector('button[aria-label="Export"]')!
      .dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  });
  await act(async () => withText('[role="menuitem"]', "Send to Obsidian again")!.click());
  expect(sends()).toHaveLength(1);
});

it("offers to send a note that is gone", async () => {
  answer("open_in_obsidian", false);
  answer("send_to_obsidian", { status: "sent" });
  await show({ obsidian: sent }, "/v");

  await clickButton("Open in Obsidian");
  await clickButton("Send again");

  expect(sends()).toEqual([["send_to_obsidian", { id: "a", kind: "transcript", replace: false }]]);
});

it("sends again to another vault", async () => {
  await show({ obsidian: sent }, "/other");

  expect(withText("button", "Send to Obsidian")).toBeDefined();
  expect(withText("button", "Open in Obsidian")).toBeUndefined();
});

it("warns when the note was saved without the template", async () => {
  answer("send_to_obsidian", { status: "sent", warning: "no template" });
  await show({}, "/v");

  await clickButton("Send to Obsidian");

  expect(onError.mock.calls).toEqual([["no template"]]);
});

const summary = {
  provider: "openai",
  model: "m-1",
  createdAt: "2026-12-21T15:00:00-03:00",
  overview: "A equipe remarcou a reunião.",
  sections: [{ title: "Próximos passos", paragraphs: ["Até terça."], bullets: ["Avisar a Ana"] }],
};
const idle = { active: null, queued: [], errors: {} };

/** Opens the tab of the summary. */
async function showSummary(
  saved: unknown,
  {
    provider = "openai" as "openai" | null,
    state = idle as unknown,
    said = lines as unknown,
    vault = null as string | null,
    changes = {} as Partial<Recording>,
  } = {},
) {
  onOpenIntegrations.mockReset();
  const usual = invoke.getMockImplementation()!;
  invoke.mockImplementation(async (command: string, ...rest: unknown[]) => {
    if (command === "get_summary") return saved;
    if (command === "get_summary_state") return state;
    if (command === "get_transcript") return said;
    return usual(command, ...rest);
  });
  await show(changes, vault, provider);
  await choose(tab("Summary")!);
}
const pressText = (text: string) =>
  act(async () =>
    [...document.querySelectorAll("button")].find((element) => element.textContent === text)!.click(),
  );
const send = (name: string, payload: unknown) =>
  act(async () => listeners.get(name)!({ payload }));
const asked = () => invoke.mock.calls.filter(([command]) => command === "summarize_recording");

it("has no summary tab without a transcript", async () => {
  await show({ transcription: "none" }, null, "openai");

  expect(tab("Summary")).toBeUndefined();
});

it("without a provider leads to the settings", async () => {
  await showSummary(null, { provider: null });
  await pressText("Open Integrations");

  expect(onOpenIntegrations).toHaveBeenCalled();
});

it("says who receives the text before the first summary", async () => {
  await showSummary(null);
  expect(container.textContent).toContain("will be sent to OpenAI");

  await pressText("Make summary");

  expect(invoke).toHaveBeenCalledWith("summarize_recording", { id: "a" });
});

it("shows progress and can be cancelled", async () => {
  await showSummary(null, { state: { ...idle, queued: ["a"] } });
  expect(container.textContent).toContain("Making the summary…");

  await pressText("Cancel");

  expect(invoke).toHaveBeenCalledWith("cancel_summary", { id: "a" });
  await send("summary-state", idle);
  expect(container.textContent).not.toContain("Making the summary…");
});

it("shows a summary as soon as it is saved", async () => {
  let saved: unknown = null;
  await showSummary(null);
  const usual = invoke.getMockImplementation()!;
  invoke.mockImplementation(async (command: string, ...rest: unknown[]) =>
    command === "get_summary" ? saved : usual(command, ...rest),
  );
  saved = summary;

  await send("summary-saved", "another");
  expect(container.textContent).not.toContain(summary.overview);
  await send("summary-saved", "a");

  expect(container.textContent).toContain(summary.overview);
  expect(container.textContent).toContain("Avisar a Ana");
  expect(container.textContent).toContain("m-1");
});

it("never offers the first summary again while the new one is read", async () => {
  let finish = (_: unknown) => {};
  await showSummary(null, { state: { ...idle, active: "a" } });
  const usual = invoke.getMockImplementation()!;
  invoke.mockImplementation((command: string, ...rest: unknown[]) =>
    command === "get_summary"
      ? new Promise((resolve) => (finish = resolve))
      : usual(command, ...rest),
  );

  await send("summary-saved", "a");
  await send("summary-state", idle);
  expect(container.textContent).not.toContain("Make summary");

  await act(async () => finish(summary));
  expect(container.textContent).toContain(summary.overview);
  expect(container.textContent).not.toContain("Making the summary…");
});

it("shows only the sections that came", async () => {
  await showSummary({ ...summary, sections: [] });

  expect(container.textContent).toContain(summary.overview);
  expect(container.querySelectorAll('[role="tabpanel"] h3')).toHaveLength(0);
});

it("asks before making it again", async () => {
  await showSummary(summary);
  await pressText("Make again");
  expect(asked()).toHaveLength(0);

  const confirm = document.querySelector('[role="alertdialog"]')!;
  await act(async () => [...confirm.querySelectorAll("button")].at(-1)!.click());

  expect(asked()).toHaveLength(1);
});

it("an error does not hide the old summary", async () => {
  const errors = { a: { message: "No credit", needsModel: false } };
  await showSummary(summary, { state: { ...idle, errors } });

  expect(container.querySelector('[role="alert"]')!.textContent).toContain("No credit");
  expect(container.textContent).toContain(summary.overview);
  await pressText("Try again");
  expect(asked()).toHaveLength(1);
});

it("a model that is gone leads to the choice of another", async () => {
  const errors = { a: { message: "m-1 is gone", needsModel: true } };
  await showSummary(null, { state: { ...idle, errors } });
  await pressText("Choose model");
  expect(onOpenIntegrations).toHaveBeenCalled();

  // With the other model.
  await pressText("Try again");
  expect(asked()).toHaveLength(1);
});

it("reads and exports without a provider", async () => {
  await showSummary(summary, { provider: null });
  expect(container.textContent).toContain(summary.overview);
  expect(container.textContent).not.toContain("Make again");

  await act(async () => {
    container
      .querySelector('button[aria-label="Export"]')!
      .dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  });
  await act(async () => document.querySelector<HTMLElement>('[role="menuitem"]')!.click());

  expect(invoke).toHaveBeenCalledWith("save_summary", { id: "a", format: "markdown" });
});

it("a recording with nothing said has nothing to summarize", async () => {
  await showSummary(null, { said: [] });

  expect(container.querySelector('[role="tabpanel"][data-state="active"]')!.textContent).toBe("No speech found");
});

it("sends only the summary", async () => {
  answer("send_to_obsidian", { status: "sent" });
  // Without a provider: the summary is already here.
  await showSummary(summary, { vault: "/v", provider: null });

  await clickButton("Send to Obsidian");

  expect(sends()).toEqual([["send_to_obsidian", { id: "a", kind: "summary", replace: false }]]);
  expect(onError).toHaveBeenCalledWith("Note saved in Obsidian.", "success");
});

it("opens the note of the summary, which is not the one of the transcript", async () => {
  answer("open_in_obsidian", true);
  await showSummary(summary, { vault: "/v", changes: { obsidianSummary: sent } });

  await clickButton("Open in Obsidian");
  expect(invoke).toHaveBeenCalledWith("open_in_obsidian", { id: "a", kind: "summary" });

  await choose(tab("Transcript")!);
  expect(withText("button", "Send to Obsidian")).toBeDefined();
  expect(withText("button", "Open in Obsidian")).toBeUndefined();
});

it("asks before replacing the note of the summary", async () => {
  answer("send_to_obsidian", { status: "exists", renames: false }, { status: "sent" });
  await showSummary(summary, { vault: "/v", changes: { obsidianSummary: sent } });

  await act(async () => {
    container
      .querySelector('button[aria-label="Export"]')!
      .dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  });
  await act(async () => withText('[role="menuitem"]', "Send to Obsidian again")!.click());
  await clickButton("Replace");

  expect(sends().at(-1)).toEqual([
    "send_to_obsidian",
    { id: "a", kind: "summary", replace: true },
  ]);
});

it("has nothing to send without a summary or a vault", async () => {
  await showSummary(null, { vault: "/v" });
  expect(withText("button", "Send to Obsidian")).toBeUndefined();

  await showSummary(summary);
  expect(container.textContent).not.toContain("Obsidian");
});
