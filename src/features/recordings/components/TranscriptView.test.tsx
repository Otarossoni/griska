import { act, createRef } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { formatDuration } from "@/lib/format-duration";
import type { Hit } from "@/lib/transcript-search";
import type { RecordingPlayer } from "@/lib/use-player";
import type { TranscriptLine } from "@/lib/use-transcription";
import { TranscriptView } from "./TranscriptView";

// Each line formats its time when it is drawn, which tells how many were.
vi.mock("@/lib/format-duration", async (importOriginal) => {
  const original = await importOriginal<typeof import("@/lib/format-duration")>();
  return { ...original, formatDuration: vi.fn(original.formatDuration) };
});

const lines = [
  { kind: "microphone", start: 2, end: 4, text: "Bom dia." },
  { kind: "system", start: 65.5, end: 70, text: "Vamos começar." },
] as TranscriptLine[];

let root: Root;
let container: HTMLElement;
const playFrom = vi.fn();

const noHits: Hit[] = [];
const show = (
  positionSeconds = 0,
  isLocked = false,
  hits: Hit[] = noHits,
  current = -1,
  play: RecordingPlayer["playFrom"] = playFrom,
) =>
  act(async () =>
    root.render(
      <TranscriptView
        ref={createRef()}
        lines={lines}
        player={{ isPlaying: false, positionSeconds, playFrom: play }}
        isLocked={isLocked}
        hits={hits}
        current={current}
      />,
    ),
  );
/** The starts of the lines drawn since the last call. */
const drawn = () => {
  const calls = vi.mocked(formatDuration).mock.calls.map(([start]) => start);
  vi.mocked(formatDuration).mockClear();
  return [...new Set(calls)];
};
const click = (element: Element) => act(async () => (element as HTMLElement).click());
const labeled = (label: string) => container.querySelector(`[aria-label="${label}"]`)!;
const current = () => container.querySelector("[aria-current]")?.querySelector("p")?.textContent;

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  playFrom.mockReset();
  vi.mocked(formatDuration).mockClear();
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

it("draws no line again while the same one plays", async () => {
  await show(3, false, noHits, -1, () => undefined);
  expect(drawn()).toEqual([2, 65.5]);

  await show(3.1, false, noHits, -1, () => undefined);
  expect(drawn()).toEqual([]);
  expect(current()).toBe("Bom dia.");

  await show(66);
  expect(current()).toBe("Vamos começar.");
});

it("plays with the newest function", async () => {
  const newest = vi.fn();
  await show(3);
  await show(3.1, false, noHits, -1, newest);

  await click(container.querySelectorAll("p")[1]!);
  expect(newest.mock.calls).toEqual([[65.5]]);
  expect(playFrom).not.toHaveBeenCalled();
});

it("draws only the line of a hit again", async () => {
  const both: Hit[] = [{ line: 0, start: 0, end: 3 }, ...hits];
  await show(0);
  drawn();
  await show(0, false, hits, 0);
  expect(drawn()).toEqual([65.5]);

  await show(0, false, both, 0);
  drawn();
  await show(0, false, both, 1);
  expect(drawn()).toEqual([2, 65.5]);
  await show(0, false, both, 2);
  expect(drawn()).toEqual([65.5]);

  const marks = [...container.querySelectorAll("mark")];
  expect(marks.map((mark) => mark.getAttribute("data-hit"))).toEqual(["0", "1", "2"]);
  expect(marks.map((mark) => mark.getAttribute("aria-current"))).toEqual([null, null, "true"]);
});
