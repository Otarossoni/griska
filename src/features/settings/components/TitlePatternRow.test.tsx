import { act, useState } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true, invoke }));

import { TitlePatternRow } from "./TitlePatternRow";

const DEFAULT = "Gravação {date}, {time}";
let root: Root;

async function mount(initial = "") {
  const onChange = vi.fn();
  function Probe() {
    const [pattern, setPattern] = useState(initial);
    return (
      <TitlePatternRow
        pattern={pattern}
        onChange={(next) => {
          onChange(next);
          setPattern(next);
        }}
      />
    );
  }
  const container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
  await act(async () => root.render(<Probe />));
  return { onChange, container, input: container.querySelector("input")! };
}

const type = (input: HTMLInputElement, value: string) =>
  act(async () => {
    input.focus();
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, value);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });

const press = (target: Element, key: string, modifiers: KeyboardEventInit = {}) =>
  act(async () => {
    target.dispatchEvent(
      new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...modifiers }),
    );
  });

const undo = (target: Element) => press(target, "z", { ctrlKey: true });
const redo = (target: Element) => press(target, "Z", { ctrlKey: true, shiftKey: true });

const leave = (input: HTMLInputElement) => act(async () => input.blur());

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  invoke.mockImplementation(async (_: string, { pattern }: { pattern: string }) => ({
    title: `<${pattern || DEFAULT}>`,
    defaultPattern: DEFAULT,
    date: "18 dez",
    time: "14:30",
  }));
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
});

describe("TitlePatternRow", () => {
  it("shows the default pattern until another is written", async () => {
    const { input } = await mount();
    expect(input.value).toBe(DEFAULT);
  });

  it("previews every key, and saves only on Enter", async () => {
    const { input, container, onChange } = await mount();
    await type(input, "Daily {date}");
    expect(container.textContent).toContain("<Daily {date}>");
    expect(onChange).not.toHaveBeenCalled();
    await press(input, "Enter");
    expect(onChange.mock.calls).toEqual([["Daily {date}"]]);
  });

  it("saves on leaving the field", async () => {
    const { input, onChange } = await mount();
    await type(input, "Daily");
    await leave(input);
    expect(onChange.mock.calls).toEqual([["Daily"]]);
  });

  it("undoes with Escape, and does not save it afterwards", async () => {
    const { input, onChange } = await mount("Daily");
    await type(input, "Other");
    await press(input, "Escape");
    expect(input.value).toBe("Daily");
    await leave(input);
    expect(onChange).not.toHaveBeenCalled();
  });

  it("goes back to the default when left empty or equal to it", async () => {
    for (const text of ["  ", DEFAULT]) {
      const { input, onChange } = await mount("Daily");
      await type(input, text);
      await leave(input);
      expect(onChange.mock.calls).toEqual([[""]]);
      expect(input.value).toBe(DEFAULT);
      await act(async () => root.unmount());
    }
  });

  it("undoes and redoes with the keyboard, even after saving", async () => {
    const { input, onChange } = await mount("Daily");
    await type(input, "Weekly");
    await press(input, "Enter");
    await undo(input);
    expect(input.value).toBe("Daily");
    await undo(input);
    expect(input.value).toBe("Daily");
    await redo(input);
    expect(input.value).toBe("Weekly");
    await undo(input);
    await leave(input);
    expect(onChange.mock.calls).toEqual([["Weekly"], ["Daily"]]);
  });

  it("undoes quick typing at once, and gives back what Escape discarded", async () => {
    const { input } = await mount("Daily");
    await type(input, "Daily 1");
    await type(input, "Daily 12");
    await press(input, "Escape");
    expect(input.value).toBe("Daily");
    await undo(input);
    expect(input.value).toBe("Daily 12");
    await undo(input);
    expect(input.value).toBe("Daily");
  });

  it("undoes a variable from the list or from the field", async () => {
    const { input, container, onChange } = await mount("Daily ");
    await act(async () => container.querySelector("button")!.click());
    const option = [...document.querySelectorAll("button")].find((button) =>
      button.textContent?.includes("{date}"),
    )!;
    await act(async () => option.click());
    await undo(option);
    expect(onChange.mock.calls.at(-1)).toEqual(["Daily"]);
    await act(async () => option.click());
    await undo(input);
    expect(input.value).toBe("Daily");
  });

  it("inserts variables where the cursor was", async () => {
    const { input, container, onChange } = await mount("Daily ok");
    await act(async () => {
      input.focus();
      input.setSelectionRange(6, 6);
      input.blur();
    });
    await act(async () => container.querySelector("button")!.click());
    const option = (text: string) =>
      [...document.querySelectorAll("button")].find((button) => button.textContent?.includes(text))!;
    await act(async () => option("{date}").click());
    await act(async () => option("{time}").click());
    expect(onChange.mock.calls).toEqual([["Daily {date}ok"], ["Daily {date}{time}ok"]]);
  });
});
