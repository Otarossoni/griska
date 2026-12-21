import { act, createRef } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Hit } from "@/lib/transcript-search";
import type { TranscriptLine } from "@/lib/use-transcription";
import { TranscriptView } from "./TranscriptView";

const lines = [
  { kind: "microphone", start: 2, end: 4, text: "Bom dia." },
  { kind: "system", start: 65.5, end: 70, text: "Vamos começar." },
] as TranscriptLine[];

let root: Root;
let container: HTMLElement;
const playFrom = vi.fn();

const show = (positionSeconds = 0, isLocked = false, hits: Hit[] = [], current = -1) =>
  act(async () =>
    root.render(
      <TranscriptView
        ref={createRef()}
        lines={lines}
        player={{ isPlaying: false, positionSeconds, playFrom }}
        isLocked={isLocked}
        hits={hits}
        current={current}
      />,
    ),
  );
const click = (element: Element) => act(async () => (element as HTMLElement).click());
const labeled = (label: string) => container.querySelector(`[aria-label="${label}"]`)!;
const current = () => container.querySelector("[aria-current]")?.querySelector("p")?.textContent;

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  playFrom.mockReset();
  container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
});

afterEach(async () => {
  vi.restoreAllMocks();
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

it("plays from the line or from its time, once", async () => {
  await show();

  await click(container.querySelectorAll("p")[1]!);
  expect(playFrom.mock.calls).toEqual([[65.5]]);

  await click(labeled("Play from 0:02"));
  expect(playFrom.mock.calls).toEqual([[65.5], [2]]);
});

it("lets the text be selected without playing", async () => {
  await show();
  vi.spyOn(window, "getSelection").mockReturnValue({ isCollapsed: false } as Selection);

  await click(container.querySelectorAll("p")[0]!);
  expect(playFrom).not.toHaveBeenCalled();
});

it("does not play while locked", async () => {
  await show(0, true);

  await click(container.querySelectorAll("p")[0]!);
  await click(labeled("Play from 0:02"));
  expect(playFrom).not.toHaveBeenCalled();
});

it("marks the line being played", async () => {
  await show(0);
  expect(current()).toBeUndefined();
  await show(1);
  expect(current()).toBeUndefined();
  await show(30);
  expect(current()).toBe("Bom dia.");
  await show(65.49);
  expect(current()).toBe("Vamos começar.");
});

const hits: Hit[] = [
  { line: 1, start: 0, end: 3 },
  { line: 1, start: 6, end: 8 },
];

it("highlights the hits, and marks the current one", async () => {
  await show(0, false, hits, 1);

  const marks = [...container.querySelectorAll("mark")];
  expect(marks.map((mark) => mark.textContent)).toEqual(["Vam", "co"]);
  expect(marks.map((mark) => mark.getAttribute("aria-current"))).toEqual([null, "true"]);
  expect(container.querySelectorAll("p")[1]!.textContent).toBe("Vamos começar.");

  await click(marks[0]!);
  expect(playFrom.mock.calls).toEqual([[65.5]]);
});

it("scrolls to the current hit", async () => {
  const scroll = vi.spyOn(Element.prototype, "scrollIntoView").mockImplementation(() => {});
  await show(0, false, hits, 0);
  await show(0, false, hits, 1);

  const marks = container.querySelectorAll("mark");
  expect(marks).toHaveLength(2);
  expect(scroll.mock.contexts.at(-1)).toBe(marks[1]);
});
