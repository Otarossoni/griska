import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Recording } from "@/lib/recording";
import { RECORDING_ID_ATTRIBUTE, useLibraryKeys } from "./use-library-keys";
import { useSelection } from "./use-selection";

const recording = (id: string, state: Recording["state"] = "ready"): Recording => ({
  id,
  title: `Sprint ${id}`,
  recordedAt: "2026-12-21T10:00:00",
  durationSeconds: 60,
  sizeBytes: 1000,
  format: "flac",
  state,
  recovered: false,
  tracks: [],
  warnings: [],
  waveform: [],
  transcription: "none",
});

const items = [recording("1"), recording("2"), recording("3", "converting")];

let hook!: ReturnType<typeof useLibraryKeys>;
let selection!: ReturnType<typeof useSelection>;
let container: HTMLDivElement;
let root: Root;

function Probe() {
  selection = useSelection(items);
  hook = useLibraryKeys(items, selection);
  return (
    <ul>
      {items.map(({ id }) => (
        <li key={id} {...{ [RECORDING_ID_ATTRIBUTE]: id }}>
          <button type="button">{id}</button>
        </li>
      ))}
      <input aria-label="search" />
    </ul>
  );
}

beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  container = document.createElement("div");
  document.body.append(container);
  root = createRoot(container);
  await act(async () => root.render(<Probe />));
});
afterEach(() => {
  act(() => root.unmount());
  container.remove();
});

const focus = (id: string) =>
  act(async () => container.querySelectorAll("button")[Number(id) - 1]?.focus());
const press = (key: string, target: Element = document.activeElement ?? document.body) =>
  act(async () => {
    target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
  });

it("renames and deletes the recording with the focus", async () => {
  await focus("2");
  await press("F2");
  expect(hook.request).toEqual({ action: "rename", recording: items[1] });

  await act(async () => hook.close());
  await press("Delete");
  expect(hook.request).toEqual({ action: "delete", recordings: [items[1]] });
});

it("acts on the selection when there is one", async () => {
  await act(async () => selection.toggle("1", false));
  await act(async () => selection.toggle("2", false));
  await focus("1");
  await press("Delete");
  expect(hook.request).toEqual({ action: "delete", recordings: [items[0], items[1]] });

  await act(async () => hook.close());
  await press("F2");
  expect(hook.request).toBeUndefined();
});

it("leaves a recording being saved alone", async () => {
  await focus("3");
  await press("Delete");
  expect(hook.request).toBeUndefined();
});

it("leaves the keys to a field", async () => {
  await focus("1");
  await press("Delete", container.querySelector("input")!);
  expect(hook.request).toBeUndefined();
});

it("does nothing without a recording", async () => {
  await press("F2", document.body);
  expect(hook.request).toBeUndefined();
});
