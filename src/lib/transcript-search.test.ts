import { act, createElement } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { findHits, useTranscriptSearch } from "./transcript-search";

it("ignores accents and capitals", () => {
  expect(findHits(["Reunião de pauta"], "reuniao")).toEqual([{ line: 0, start: 0, end: 7 }]);
  expect(findHits(["bom dia"], "BOM")).toEqual([{ line: 0, start: 0, end: 3 }]);
});

it("finds every time in a line, and in every line", () => {
  expect(findHits(["a ba BA"], "ba")).toEqual([
    { line: 0, start: 2, end: 4 },
    { line: 0, start: 5, end: 7 },
  ]);
  expect(findHits(["x", "uma vez"], "vez")).toEqual([{ line: 1, start: 4, end: 7 }]);
});

it("takes the term as it is", () => {
  expect(findHits(["custa 1.5 (mil)"], "1.5 (")).toEqual([{ line: 0, start: 6, end: 11 }]);
  expect(findHits(["x"], "(")).toEqual([]);
});

it("keeps the place of letters that become two", () => {
  expect(findHits(["ﬁm do ﬁm"], "fim")).toEqual([
    { line: 0, start: 0, end: 2 },
    { line: 0, start: 6, end: 8 },
  ]);
});

it("counts a character once, even when it becomes several", () => {
  expect(findHits(["Wait…"], ".")).toEqual([{ line: 0, start: 4, end: 5 }]);
});

it("keeps letters of their own, such as й", () => {
  expect(findHits(["мой мои"], "мой")).toEqual([{ line: 0, start: 0, end: 3 }]);
  expect(findHits(["ёж"], "еж")).toEqual([]);
});

it("keeps a separate accent inside the hit", () => {
  expect(findHits(["cafe\u0301 x"], "cafe")).toEqual([{ line: 0, start: 0, end: 5 }]);
});

it("finds nothing without a term", () => {
  expect(findHits(["a"], "")).toEqual([]);
  expect(findHits(["a b"], "  ")).toEqual([]);
});

let root: Root;
let search: ReturnType<typeof useTranscriptSearch>;

function Probe({ texts }: { texts: string[] }) {
  search = useTranscriptSearch(texts);
  return null;
}

beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  root = createRoot(document.body.appendChild(document.createElement("div")));
  await act(async () => root.render(createElement(Probe, { texts: ["dia a dia"] })));
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

it("goes around the hits", async () => {
  expect(search.current).toBe(-1);
  await act(async () => search.setTerm("dia"));
  expect(search.hits).toHaveLength(2);
  expect(search.current).toBe(0);

  await act(async () => search.previous());
  expect(search.current).toBe(1);
  await act(async () => search.next());
  expect(search.current).toBe(0);
  await act(async () => search.next());
  await act(async () => search.next());
  expect(search.current).toBe(0);
});

it("starts again with another term, and clears", async () => {
  await act(async () => search.setTerm("dia"));
  await act(async () => search.next());
  await act(async () => search.setTerm("di"));
  expect(search.current).toBe(0);

  await act(async () => search.clear());
  expect(search.term).toBe("");
  expect(search.hits).toEqual([]);
  expect(search.current).toBe(-1);
});
