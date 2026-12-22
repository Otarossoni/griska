import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true, invoke }));

import type { Settings } from "@/lib/use-settings";
import { SummarySettings } from "./SummarySettings";

let root: Root;
let container: HTMLElement;
const save = vi.fn();
const onError = vi.fn();
const models = [{ id: "m-1", shutdownDate: null }, { id: "m-2", shutdownDate: "2027-01-14" }];
const connected = { summaryProvider: "openai", summaryModel: "m-1" } as const;

/** What each command gives. An `Error` makes it fail. */
async function show(changes: Partial<Settings> = {}, answers: Record<string, unknown> = {}) {
  invoke.mockImplementation(async (command: string) => {
    const answer = answers[command];
    if (answer instanceof Error) throw answer.message;
    if (answer !== undefined) return answer;
    return ["check_provider", "list_provider_models"].includes(command) ? models : null;
  });
  const settings = {
    summaryProvider: null,
    summaryModel: null,
    summaryAuto: false,
    ...changes,
  } as Settings;
  await act(async () =>
    root.render(<SummarySettings settings={settings} save={save} onError={onError} />),
  );
}

const button = (text: string, inside: ParentNode = document) =>
  [...inside.querySelectorAll("button")].find((element) => element.textContent === text)!;
const click = (text: string, inside?: ParentNode) =>
  act(async () => button(text, inside).click());
const dialog = () => document.querySelector<HTMLElement>("[role=dialog]");
const keyField = () => dialog()!.querySelector("input")!;
const called = (command: string) => invoke.mock.calls.filter(([name]) => name === command);

async function typeKey(key: string) {
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(keyField(), key);
    keyField().dispatchEvent(new Event("input", { bubbles: true }));
  });
}

/** Picks in the menu of the models. */
async function pick(model: string) {
  const menu = [...document.querySelectorAll("button")].find((element) =>
    element.getAttribute("aria-label")?.startsWith("Model:"),
  )!;
  await act(async () => {
    menu.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  });
  const item = [...document.querySelectorAll<HTMLElement>("[role=menuitemradio]")].find((element) =>
    element.textContent!.startsWith(model),
  )!;
  await act(async () => item.click());
}

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.clearAllMocks();
  container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

it("connects with a key and a model", async () => {
  await show();
  await click("Connect");
  await typeKey("sk-a");
  await click("Continue");

  expect(invoke).toHaveBeenCalledWith("check_provider", { provider: "openai", key: "sk-a" });
  expect(called("connect_provider")).toHaveLength(0);
  expect(button("Connect", dialog()!).disabled).toBe(true);

  await pick("m-2");
  await click("Connect", dialog()!);

  expect(invoke.mock.calls.slice(-2)).toEqual([
    ["check_model", { provider: "openai", key: "sk-a", model: "m-2" }],
    ["connect_provider", { provider: "openai", key: "sk-a" }],
  ]);
  expect(save).toHaveBeenCalledWith({ summaryProvider: "openai", summaryModel: "m-2" });
  expect(dialog()).toBeNull();
});

it("a refused key keeps the dialog open", async () => {
  await show({}, { check_provider: new Error("The key was refused") });
  await click("Connect");
  await typeKey("sk-a");
  await click("Continue");

  expect(dialog()!.querySelector("[role=alert]")!.textContent).toBe("The key was refused");
  expect(save).not.toHaveBeenCalled();
});

it("a model that cannot summarize is not saved", async () => {
  await show({}, { check_model: new Error("Choose another one") });
  await click("Connect");
  await typeKey("sk-a");
  await click("Continue");
  await pick("m-1");
  await click("Connect", dialog()!);

  expect(dialog()!.querySelector("[role=alert]")!.textContent).toBe("Choose another one");
  expect(called("connect_provider")).toHaveLength(0);
  expect(save).not.toHaveBeenCalled();
});

it("says what leaves the computer before connecting", async () => {
  await show();
  await click("Connect");

  expect(dialog()!.textContent).toContain("sent to OpenAI");
  expect(dialog()!.textContent).toContain("audio is never sent");
});

it("the key is hidden and forgotten", async () => {
  await show();
  await click("Connect");
  expect(keyField().type).toBe("password");
  await typeKey("sk-a");
  await click("Cancel");
  await click("Connect");

  expect(keyField().value).toBe("");
});

it("changes the model once it is checked", async () => {
  await show(connected);
  expect(called("list_provider_models")).toHaveLength(0);

  await pick("m-2");

  expect(invoke).toHaveBeenCalledWith("list_provider_models", { provider: "openai" });
  expect(invoke).toHaveBeenCalledWith("check_model", { provider: "openai", key: null, model: "m-2" });
  expect(save).toHaveBeenCalledWith({ summaryModel: "m-2" });
});

it("keeps the model when the new one cannot summarize", async () => {
  await show(connected, { check_model: new Error("Choose another one") });

  await pick("m-2");

  expect(onError).toHaveBeenCalledWith("Choose another one");
  expect(save).not.toHaveBeenCalled();
});

it("shows when a model will be shut down", async () => {
  await show(connected);
  await pick("m-1");

  await act(async () => {
    container
      .querySelector('button[aria-label^="Model:"]')!
      .dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  });

  expect(document.querySelector("[role=menu]")!.textContent).toContain("2027");
});

it("keeps the chosen model on the screen when the list fails", async () => {
  await show(connected, { list_provider_models: new Error("Offline") });
  await act(async () => {
    container
      .querySelector('button[aria-label^="Model:"]')!
      .dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  });

  expect(onError).toHaveBeenCalledWith("Offline");
  expect(container.querySelector('button[aria-label="Model: m-1"]')).not.toBeNull();
});

it("a new key keeps the model", async () => {
  await show(connected);
  await click("Change key");
  await typeKey("sk-b");
  await click("Continue");

  const key = { provider: "openai", key: "sk-b" };
  const commands = invoke.mock.calls.filter(([name]) => /^(check|connect)_/.test(name));
  expect(commands).toEqual([
    ["check_provider", key],
    ["check_model", { ...key, model: "m-1" }],
    ["connect_provider", key],
  ]);
  expect(save).toHaveBeenCalledWith({ summaryProvider: "openai", summaryModel: "m-1" });
  expect(dialog()).toBeNull();
});

it("a new key that cannot make summaries does not take the place of the old one", async () => {
  await show(connected, { check_model: new Error("Not allowed") });
  await click("Change key");
  await typeKey("sk-b");
  await click("Continue");

  expect(called("connect_provider")).toHaveLength(0);
  expect(save).not.toHaveBeenCalled();
  expect(dialog()!.textContent).toContain("Not allowed");
  // Another model may work, and so may another key.
  expect(dialog()!.querySelector('button[aria-label="Model: m-1"]')).not.toBeNull();
  await click("Back");
  expect(keyField().value).toBe("sk-b");
});

it("disconnects", async () => {
  await show(connected);
  await click("Disconnect");

  expect(invoke).toHaveBeenCalledWith("disconnect_provider", { provider: "openai" });
  expect(save).toHaveBeenCalledWith({
    summaryProvider: null,
    summaryModel: null,
    summaryAuto: false,
  });
});

it("giving up during the test of the key or the model connects nothing", async () => {
  for (const [step, settings] of [
    ["check_provider", connected],
    ["check_model", {}],
  ] as const) {
    let finish = (_: unknown) => {};
    const waiting = new Promise((resolve) => (finish = resolve));
    await show(settings, { [step]: waiting });
    await click(step === "check_provider" ? "Change key" : "Connect");
    await typeKey("sk-b");
    await click("Continue");
    if (step === "check_model") {
      await pick("m-1");
      await click("Connect", dialog()!);
    }
    await click("Cancel");
    await act(async () => finish(step === "check_provider" ? models : null));

    expect(called("connect_provider")).toHaveLength(0);
    expect(save).not.toHaveBeenCalled();
  }
});

it("goes back to the key", async () => {
  await show();
  await click("Connect");
  await typeKey("sk-a");
  await click("Continue");
  await click("Back");

  expect(keyField().value).toBe("sk-a");
});

it("stays connected when the key cannot be deleted", async () => {
  await show(connected, { disconnect_provider: new Error("Locked") });
  await click("Disconnect");

  expect(onError).toHaveBeenCalledWith("Locked");
  expect(save).not.toHaveBeenCalled();
});

it("automatic summaries start off", async () => {
  await show(connected);
  const toggle = container.querySelector<HTMLElement>("[role=switch]")!;

  expect(toggle.getAttribute("aria-checked")).toBe("false");
  await act(async () => toggle.click());
  expect(save).toHaveBeenCalledWith({ summaryAuto: true });
});
