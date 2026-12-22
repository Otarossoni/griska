import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { Select } from "./Select";

let root: Root;
const onChange = vi.fn();
const names = ["openai/gpt-5", "google/gemini-flash", "google/gemini-pro"];
const texts = { label: "Search models", empty: "No model found" };

const show = (values: string[], search?: typeof texts) =>
  act(async () =>
    root.render(
      <Select
        label="Model"
        value={undefined}
        options={values.map((value) => ({ value, label: value }))}
        onChange={onChange}
        search={search}
      />,
    ),
  );
const press = (target: Element, key: string) =>
  act(async () => {
    target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
  });
const open = () => press(document.querySelector("button")!, "Enter");
const field = () => document.querySelector<HTMLInputElement>("input[type=search]");
const items = () =>
  [...document.querySelectorAll<HTMLElement>("[role=menuitemradio]")].map(
    (item) => item.textContent,
  );
const type = (text: string) =>
  act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(field(), text);
    field()!.dispatchEvent(new Event("input", { bubbles: true }));
  });

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.clearAllMocks();
  root = createRoot(document.body.appendChild(document.createElement("div")));
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

it("has no search unless asked to", async () => {
  await show(names);
  await open();

  expect(field()).toBeNull();
  expect(items()).toEqual(names);
});

it("finds by every word, in any order, and Enter picks the first", async () => {
  await show(names, texts);
  await open();
  expect(document.activeElement).toBe(field());
  const list = document.querySelector("[role=menu] [role=group]")!;
  list.scrollTop = 50;
  await type(" PRO google ");
  expect(list.scrollTop).toBe(0);

  expect(items()).toEqual(["google/gemini-pro"]);
  await press(field()!, "Enter");
  expect(onChange).toHaveBeenCalledWith("google/gemini-pro");
  expect(field()).toBeNull();
  // The closed menu gives the focus back in a timer. If late, it would close the next one.
  await vi.waitFor(() => expect(document.activeElement).toBe(document.querySelector("button")));
  await open();
  expect(field()!.value).toBe("");
});

it("says when nothing is found, and picks nothing", async () => {
  await show(names, texts);
  await open();
  await type("claude");
  await press(field()!, "Enter");

  expect(document.querySelector("[role=menu]")!.textContent).toContain("No model found");
  expect(onChange).not.toHaveBeenCalled();
});

it("the arrows go from the search to the list and back", async () => {
  await show(names, texts);
  await open();
  await press(field()!, "ArrowDown");
  expect(document.activeElement!.textContent).toBe(names[0]);
  await press(document.activeElement!, "ArrowUp");

  expect(document.activeElement).toBe(field());
});

it("the search shows up when the options come with the menu open", async () => {
  await show(names.slice(0, 1));
  await open();
  await show(names, texts);

  expect(document.activeElement).toBe(field());
  expect(items()).toEqual(names);
});
