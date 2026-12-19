import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true, invoke }));

import { StorageSettings } from "./StorageSettings";

let root: Root;
const onError = vi.fn();
const opened = () => invoke.mock.calls.filter(([name]) => name === "open_recordings_folder");
const dialog = () => document.querySelector("[role=alertdialog]");
const click = (element: Element) => act(async () => (element as HTMLElement).click());

beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  invoke.mockReset().mockResolvedValue(undefined);
  onError.mockReset();
  const container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
  await act(async () => root.render(<StorageSettings onError={onError} />));
  await click(container.querySelector("button")!);
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

it("warns before opening the folder", async () => {
  expect(dialog()).not.toBeNull();
  expect(opened()).toHaveLength(0);

  await click(dialog()!.querySelectorAll("button")[1]!);

  expect(opened()).toHaveLength(1);
  expect(dialog()).toBeNull();
});

it("does not open the folder when cancelled", async () => {
  await click(dialog()!.querySelectorAll("button")[0]!);

  expect(dialog()).toBeNull();
  expect(opened()).toHaveLength(0);
});

it("reports a folder that could not be opened", async () => {
  invoke.mockRejectedValue("no file manager");

  await click(dialog()!.querySelectorAll("button")[1]!);

  expect(onError).toHaveBeenCalledWith("no file manager");
});
