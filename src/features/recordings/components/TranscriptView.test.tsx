import { act, createRef } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { TranscriptLine } from "@/lib/use-transcription";
import { TranscriptView } from "./TranscriptView";

const lines = [
  { kind: "microphone", start: 2, end: 4, text: "Bom dia." },
  { kind: "system", start: 65.5, end: 70, text: "Vamos começar." },
] as TranscriptLine[];

let root: Root;
let container: HTMLElement;
const playFrom = vi.fn();
const saveMarkdown = vi.fn();

const show = (positionSeconds = 0, isLocked = false) =>
  act(async () =>
    root.render(
      <TranscriptView
        ref={createRef()}
        lines={lines}
        player={{ isPlaying: false, positionSeconds, playFrom }}
        isLocked={isLocked}
        isSavingMarkdown={false}
        onSaveMarkdown={saveMarkdown}
      />,
    ),
  );
const click = (element: Element) => act(async () => (element as HTMLElement).click());
const labeled = (label: string) => container.querySelector(`[aria-label="${label}"]`)!;
const current = () => container.querySelector("[aria-current]")?.querySelector("p")?.textContent;

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  playFrom.mockReset();
  saveMarkdown.mockReset();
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

it("saves the transcript as Markdown, even while locked", async () => {
  await show(0, true);

  const button = labeled("Export Markdown");
  expect(button.getAttribute("title")).toBe("Export Markdown");
  await click(button);
  expect(saveMarkdown).toHaveBeenCalledOnce();
  expect(playFrom).not.toHaveBeenCalled();
});
