import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { TextMenu } from "./TextMenu";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke, isTauri: () => false }));

let root: Root;
const onBlur = vi.fn();
const onFailure = vi.fn();
const execCommand = vi.fn();

beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.clearAllMocks();
  invoke.mockImplementation(async (command: string) =>
    command === "read_copied_text" ? "one\ntwo" : null,
  );
  document.execCommand = execCommand;
  root = createRoot(document.body.appendChild(document.createElement("div")));
  await act(async () =>
    root.render(
      <>
        <b id="card">Card</b>
        <p id="text">Some text</p>
        <p id="other">Other</p>
        <input id="field" defaultValue="hello world" onBlur={onBlur} />
        <input id="key" type="password" defaultValue="secret" />
        <input id="slider" type="range" />
        <TextMenu onFailure={onFailure} />
      </>,
    ),
  );
});

afterEach(async () => {
  window.getSelection()?.removeAllRanges();
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

const element = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const rightClick = (id: string) =>
  act(async () => {
    element(id).dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true }));
  });
const buttons = () => [...document.querySelectorAll<HTMLButtonElement>("[role=menuitem]")];
const enabled = () => buttons().map((button) => !button.disabled);
const press = (key: string) =>
  act(async () => {
    document.body.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true }));
  });
function select(id: string, start: number, end: number) {
  const field = element<HTMLInputElement>(id);
  field.focus();
  field.setSelectionRange(start, end);
}

it("opens only where there is a text", async () => {
  await rightClick("card");
  expect(buttons()).toHaveLength(0);
  await rightClick("slider");
  expect(buttons()).toHaveLength(0);

  window.getSelection()!.selectAllChildren(element("text"));
  await rightClick("other");
  expect(buttons()).toHaveLength(0);
  await rightClick("text");
  expect(buttons()).toHaveLength(1);
});

it("copies the selected text", async () => {
  window.getSelection()!.selectAllChildren(element("text"));
  await rightClick("text");
  await act(async () => buttons()[0]!.click());

  expect(invoke).toHaveBeenCalledWith("copy_text", { text: "Some text" });
  expect(buttons()).toHaveLength(0);
});

it("cuts and pastes in a field, which keeps the focus", async () => {
  select("field", 0, 5);
  await rightClick("field");
  expect(enabled()).toEqual([true, true, true]);
  await act(async () => buttons()[0]!.click());
  expect(invoke).toHaveBeenCalledWith("copy_text", { text: "hello" });
  expect(execCommand).toHaveBeenCalledWith("delete", false, undefined);

  await rightClick("field");
  await act(async () => buttons()[2]!.click());
  expect(execCommand).toHaveBeenLastCalledWith("insertText", false, "one two");
  expect(onBlur).not.toHaveBeenCalled();
});

it("does not cut what could not be copied", async () => {
  invoke.mockRejectedValue("Could not copy");
  select("field", 0, 5);
  await rightClick("field");
  await act(async () => buttons()[0]!.click());

  expect(execCommand).not.toHaveBeenCalled();
  expect(onFailure).toHaveBeenCalledWith("Could not copy");
});

it("only pastes in a password", async () => {
  select("key", 0, 6);
  await rightClick("key");

  expect(enabled()).toEqual([false, false, true]);
});

it("works with the keyboard", async () => {
  select("field", 0, 5);
  await rightClick("field");
  await press("ArrowDown");
  await press("ArrowDown");
  await press("Enter");
  expect(invoke).toHaveBeenCalledWith("copy_text", { text: "hello" });

  await rightClick("field");
  await press("Escape");
  expect(buttons()).toHaveLength(0);
});
