import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => false, invoke }));

import type { Recording } from "@/lib/recording";
import { RecordingMenu } from "./RecordingMenu";

let root: Root;
const calls = { onDeleted: vi.fn(), onNotice: vi.fn() };

/** Opens the menu with the keyboard and returns its items. */
async function open(state: Recording["state"] = "ready", canRename = false) {
  const container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
  const recording = { id: "a", title: "Daily", state } as Recording;
  await act(async () =>
    root.render(<RecordingMenu recording={recording} canRename={canRename} {...calls} />),
  );
  const trigger = container.querySelector("button")!;
  await act(async () => {
    trigger.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  });
  return [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')];
}

/** Presses the last button of the dialog, which does what it asks about. */
const confirm = () =>
  act(async () => {
    [...document.querySelectorAll<HTMLElement>('[role*="dialog"] button')].at(-1)!.click();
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
  vi.clearAllMocks();
  invoke.mockResolvedValue({ message: "done", isComplete: true });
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
  expect(calls.onNotice).toHaveBeenCalledWith("done", "success");
});

it("asks before opening the folder", async () => {
  const items = await open();
  await act(async () => items[0]!.click());
  expect(invoke).not.toHaveBeenCalled();
  await confirm();
  expect(invoke.mock.calls).toEqual([["open_recording_folder", { id: "a" }]]);
});

it("asks before deleting, and says when it is done", async () => {
  const items = await open();
  await act(async () => items[2]!.click());
  expect(invoke).not.toHaveBeenCalled();
  await confirm();
  expect(invoke.mock.calls).toEqual([["delete_recordings", { ids: ["a"] }]]);
  expect(calls.onDeleted).toHaveBeenCalledOnce();
});

it("does not leave a recording that could not be deleted", async () => {
  invoke.mockRejectedValue("in use");
  const items = await open();
  await act(async () => items[2]!.click());
  await confirm();
  expect(calls.onNotice).toHaveBeenCalledWith("in use");
  expect(calls.onDeleted).not.toHaveBeenCalled();
});

it.each([
  ["  Weekly ", [["rename_recording", { id: "a", title: "Weekly" }]]],
  ["  ", []],
  ["Daily", []],
])("renames to %j", async (name, expected) => {
  const items = await open("ready", true);
  await act(async () => items[0]!.click());
  document.querySelector<HTMLInputElement>('input[name="title"]')!.value = name;
  await confirm();
  expect(invoke.mock.calls).toEqual(expected);
  expect(document.querySelector('[role="dialog"]')).toBeNull();
});

it("neither exports nor deletes while the files are being converted", async () => {
  const items = await open("converting");
  expect(items.map((item) => item.hasAttribute("data-disabled"))).toEqual([false, true, true]);
});
