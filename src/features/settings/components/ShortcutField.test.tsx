import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => false, invoke }));

import { ShortcutField } from "./ShortcutField";

let root: Root;

async function mount() {
  const onChange = vi.fn();
  const container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
  await act(async () =>
    root.render(
      <ShortcutField
        action="record"
        name="Gravar"
        label="Meta+Alt+G"
        onChange={onChange}
        onError={vi.fn()}
      />,
    ),
  );
  const [remove, field] = container.querySelectorAll("button");
  return { onChange, remove: remove!, field: field!, container };
}

const press = (target: Element, key: string, code: string, held: KeyboardEventInit = {}) =>
  act(async () => {
    target.dispatchEvent(
      new KeyboardEvent("keydown", { key, code, bubbles: true, cancelable: true, ...held }),
    );
  });

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  invoke.mockReset();
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
});

describe("ShortcutField", () => {
  it("takes the keys after a click, and silences the old ones meanwhile", async () => {
    const { field, onChange } = await mount();
    await act(async () => field.click());
    expect(invoke.mock.calls).toEqual([["capture_shortcut", { isCapturing: true }]]);
    await press(field, "Super", "MetaLeft");
    await press(field, "h", "KeyH", { altKey: true });
    expect(onChange.mock.calls).toEqual([["Meta+Alt+H"]]);
    expect(invoke.mock.lastCall).toEqual(["capture_shortcut", { isCapturing: false }]);
  });

  it("ignores keys used to type, and leaves with Escape", async () => {
    const { field, onChange } = await mount();
    await act(async () => field.click());
    await press(field, "h", "KeyH");
    expect(field.textContent).not.toBe("Meta+Alt+G");
    await press(field, "Escape", "Escape");
    expect(field.textContent).toBe("Meta+Alt+G");
    expect(onChange).not.toHaveBeenCalled();
  });

  it("removes the keys", async () => {
    const { remove, onChange } = await mount();
    await act(async () => remove.click());
    expect(onChange.mock.calls).toEqual([[null]]);
  });
});
