import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true, invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));

import { usePolledCommand } from "./use-polled-command";

let root: Root;
/** The result of each render. */
let results: unknown[];

function Probe() {
  results.push(usePolledCommand("list", 5_000));
  return null;
}

const mount = () => act(async () => root.render(<Probe />));
const poll = () => act(async () => vi.advanceTimersByTimeAsync(5_000));

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.useFakeTimers();
  invoke.mockReset();
  results = [];
  root = createRoot(document.createElement("div"));
});

afterEach(async () => {
  await act(async () => root.unmount());
  vi.restoreAllMocks();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

it("keeps the same object while the answer is the same", async () => {
  invoke.mockImplementation(async () => ({ inputs: [{ id: "a" }] }));
  await mount();
  const first = results.at(-1);
  expect(first).toEqual({ inputs: [{ id: "a" }] });

  await poll();
  await poll();
  await poll();
  expect(invoke).toHaveBeenCalledTimes(4);
  expect(results.at(-1)).toBe(first);
  // Loading and the first answer. React may render once more before it notices.
  expect(results.length).toBeLessThanOrEqual(3);
});

it("takes a different answer", async () => {
  invoke.mockResolvedValueOnce({ inputs: ["a"] }).mockResolvedValueOnce({ inputs: ["b"] });
  await mount();
  await poll();

  expect(results).toEqual([undefined, { inputs: ["a"] }, { inputs: ["b"] }]);
});

it("becomes null on failure, and then recovers", async () => {
  vi.spyOn(console, "error").mockImplementation(() => {});
  invoke
    .mockResolvedValueOnce({ inputs: ["a"] })
    .mockRejectedValueOnce("busy")
    .mockResolvedValueOnce({ inputs: ["a"] });
  await mount();
  await poll();
  expect(results.at(-1)).toBeNull();

  await poll();
  expect(results.at(-1)).toEqual({ inputs: ["a"] });
});
