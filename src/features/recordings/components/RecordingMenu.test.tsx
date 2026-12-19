import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => false, invoke }));

import { RecordingMenu } from "./RecordingMenu";

let root: Root;
const calls = { onOpenFolder: vi.fn(), onDelete: vi.fn(), onNotice: vi.fn() };

/** Opens the menu with the keyboard and returns its items: folder, export and delete. */
async function open(isConverting = false) {
  const container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
  await act(async () =>
    root.render(<RecordingMenu id="a" isConverting={isConverting} {...calls} />),
  );
  const trigger = container.querySelector("button")!;
  await act(async () => {
    trigger.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  });
  return [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')];
}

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
  invoke.mockResolvedValue("done");
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

it("exports only this recording, and shows the result", async () => {
  const items = await open();
  await act(async () => items[1]!.click());

  expect(invoke.mock.calls).toEqual([["export_recordings", { ids: ["a"] }]]);
  expect(calls.onNotice).toHaveBeenCalledWith("done");
});

it("opens the folder", async () => {
  const items = await open();
  await act(async () => items[0]!.click());
  expect(calls.onOpenFolder).toHaveBeenCalledOnce();
});

it("deletes", async () => {
  const items = await open();
  await act(async () => items[2]!.click());
  expect(calls.onDelete).toHaveBeenCalledOnce();
});

it("neither exports nor deletes while the files are being converted", async () => {
  const items = await open(true);
  expect(items.map((item) => item.hasAttribute("data-disabled"))).toEqual([false, true, true]);
});
