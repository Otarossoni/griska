import { act, createRef } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { useTranscriptSearch } from "@/lib/transcript-search";
import { TranscriptToolbar } from "./TranscriptToolbar";

type Search = ReturnType<typeof useTranscriptSearch>;

let root: Root;
let container: HTMLElement;
const onExport = vi.fn();
const search = {
  term: "",
  setTerm: vi.fn(),
  hits: [],
  current: -1,
  next: vi.fn(),
  previous: vi.fn(),
  clear: vi.fn(),
} as Search;

const show = (changes: Partial<Search> = {}) =>
  act(async () =>
    root.render(
      <TranscriptToolbar
        search={{ ...search, ...changes }}
        isExporting={false}
        onExport={onExport}
        inputRef={createRef()}
      />,
    ),
  );
const input = () => container.querySelector("input")!;
const press = (key: string, shiftKey = false) =>
  act(async () => {
    input().dispatchEvent(new KeyboardEvent("keydown", { key, shiftKey, bubbles: true }));
  });
const labeled = (label: string) =>
  container.querySelector<HTMLButtonElement>(`button[aria-label="${label}"]`)!;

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
  vi.clearAllMocks();
  container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

it("searches as the user types, and moves with the keyboard", async () => {
  await show();
  await act(async () => {
    const setValue = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    setValue.call(input(), "dia");
    input().dispatchEvent(new Event("input", { bubbles: true }));
  });
  expect(search.setTerm).toHaveBeenCalledWith("dia");

  await press("Enter");
  await press("Enter", true);
  await press("Escape");
  expect(search.next).toHaveBeenCalledOnce();
  expect(search.previous).toHaveBeenCalledOnce();
  expect(search.clear).toHaveBeenCalledOnce();
});

it("counts the hits, and moves with the buttons", async () => {
  const hits = [
    { line: 0, start: 0, end: 3 },
    { line: 1, start: 0, end: 3 },
  ];
  await show({ term: "dia", hits, current: 0 });
  expect(container.textContent).toContain("1 of 2");

  await act(async () => labeled("Next result").click());
  await act(async () => labeled("Previous result").click());
  expect(search.next).toHaveBeenCalledOnce();
  expect(search.previous).toHaveBeenCalledOnce();
});

it("shows no count nor buttons before a search", async () => {
  await show();

  expect(container.querySelector('button[aria-label="Next result"]')).toBeNull();
  expect(container.querySelector('button[aria-label="Previous result"]')).toBeNull();
});

it("says when nothing was found, without moving", async () => {
  await show({ term: "xyz" });

  expect(container.textContent).toContain("No results");
  expect(labeled("Next result").disabled).toBe(true);
  expect(labeled("Previous result").disabled).toBe(true);
});

it("exports as text", async () => {
  await show();
  await act(async () => {
    labeled("Export").dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  });
  const item = [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find(
    (element) => element.textContent === "Text (.txt)",
  )!;
  await act(async () => item.click());

  expect(onExport).toHaveBeenCalledWith("text");
});
