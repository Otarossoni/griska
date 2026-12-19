import { FolderOutput } from "lucide-react";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true, invoke }));

import { FolderActionButton } from "./FolderActionButton";

let root: Root;
let button: HTMLButtonElement;
const onNotice = vi.fn();

beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  invoke.mockReset().mockResolvedValue(null);
  onNotice.mockReset();
  const container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
  await act(async () =>
    root.render(
      <FolderActionButton
        command="export_recordings"
        args={{ ids: ["a"] }}
        icon={FolderOutput}
        texts={{ start: "Export", running: "Exporting" }}
        onNotice={onNotice}
      />,
    ),
  );
  button = container.querySelector("button")!;
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

it("cannot start twice, and shows the result", async () => {
  let finish = (_: string) => {};
  invoke.mockReturnValue(new Promise<string>((resolve) => (finish = resolve)));

  await act(async () => button.click());
  expect(invoke).toHaveBeenCalledWith("export_recordings", { ids: ["a"] });
  expect(button.disabled).toBe(true);

  await act(async () => finish("done"));
  expect(button.disabled).toBe(false);
  expect(onNotice).toHaveBeenCalledWith("done");
});

it("says nothing when no folder is chosen", async () => {
  await act(async () => button.click());

  expect(onNotice).not.toHaveBeenCalled();
});

it("shows an error", async () => {
  invoke.mockRejectedValue("no space");
  await act(async () => button.click());

  expect(onNotice).toHaveBeenCalledWith("no space");
  expect(button.disabled).toBe(false);
});
