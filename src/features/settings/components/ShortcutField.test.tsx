import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => false, invoke }));

import { ShortcutField } from "./ShortcutField";

let root: Root;

async function mount() {
  const onChange = vi.fn();
  const onError = vi.fn();
  const container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
  await act(async () =>
    root.render(
      <ShortcutField
        action="record"
        name="Gravar"
        label="Meta+Alt+G"
        onChange={onChange}
        onError={onError}
      />,
    ),
  );
  const [remove, field] = container.querySelectorAll("button");
  return { onChange, onError, remove: remove!, field: field!, container };
}

const press = (target: Element, key: string, code: string, held: KeyboardEventInit = {}) =>
  act(async () => {
    target.dispatchEvent(
      new KeyboardEvent("keydown", { key, code, bubbles: true, cancelable: true, ...held }),
    );
  });

const release = (target: Element, key: string, code: string, held: KeyboardEventInit = {}) =>
  act(async () => {
    target.dispatchEvent(
      new KeyboardEvent("keyup", { key, code, bubbles: true, cancelable: true, ...held }),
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

  it("says that keys taken by another program do not arrive", async () => {
    const { field, onChange, onError } = await mount();
    await act(async () => field.click());
    await press(field, "Control", "ControlLeft", { ctrlKey: true });
    await press(field, "Alt", "AltLeft", { ctrlKey: true, altKey: true });
    // The system gives F10 to the other program, and only tells that it was released.
    await release(field, "F10", "F10", { ctrlKey: true, altKey: true });
    await release(field, "Alt", "AltLeft", { ctrlKey: true });
    expect(onError).not.toHaveBeenCalled();
    await release(field, "Control", "ControlLeft");
    expect(onError).toHaveBeenCalledTimes(1);
    expect(onChange).not.toHaveBeenCalled();
    // It goes on waiting for others.
    await press(field, "F9", "F9", { ctrlKey: true, altKey: true });
    expect(onChange.mock.calls).toEqual([["Ctrl+Alt+F9"]]);
  });

  it("says nothing when the keys arrived but cannot be used", async () => {
    const { field, onError } = await mount();
    await act(async () => field.click());
    await press(field, "Control", "ControlLeft", { ctrlKey: true });
    await press(field, "Enter", "Enter", { ctrlKey: true });
    await release(field, "Control", "ControlLeft");
    expect(onError).not.toHaveBeenCalled();
  });

  it("removes the keys", async () => {
    const { remove, onChange } = await mount();
    await act(async () => remove.click());
    expect(onChange.mock.calls).toEqual([[null]]);
  });
});
