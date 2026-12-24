import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true, invoke }));

import { en } from "@/i18n/locales/en";
import { ptBR } from "@/i18n/locales/pt-BR";
import { version } from "../../../../package.json";
import { AboutSettings } from "./AboutSettings";

let root: Root;
let container: HTMLElement;
const onError = vi.fn();

/** Whatever the language of the test environment is. */
const isShown = (text: (messages: typeof ptBR) => string) =>
  [ptBR, en].some((messages) => container.textContent!.includes(text(messages)));
const buttons = () => [...container.querySelectorAll("button")];

beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  invoke.mockReset().mockResolvedValue(null);
  onError.mockReset();
  container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
  await act(async () => root.render(<AboutSettings onError={onError} />));
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

it("shows the version and does not use the internet on its own", () => {
  expect(container.textContent).toContain(version);
  expect(invoke).not.toHaveBeenCalled();
});

it("only calls a version with a suffix a pre-release", () => {
  const isPreRelease = version.includes("-");
  expect(isShown((messages) => messages.settings.about.preRelease)).toBe(isPreRelease);
});

it("says when there is nothing newer, and checks once at a time", async () => {
  let finish = (_: null) => {};
  invoke.mockReturnValue(new Promise<null>((resolve) => (finish = resolve)));
  await act(async () => buttons()[0]!.click());
  expect(invoke).toHaveBeenCalledWith("check_for_updates");
  expect(buttons()[0]!.disabled).toBe(true);

  await act(async () => finish(null));
  expect(isShown((messages) => messages.settings.about.upToDate)).toBe(true);
  expect(buttons()[0]!.disabled).toBe(false);
});

it("leads to the downloads of a newer version", async () => {
  invoke.mockResolvedValue("9.9.0");
  await act(async () => buttons()[0]!.click());
  expect(isShown((messages) => messages.settings.about.available("9.9.0"))).toBe(true);

  await act(async () => buttons()[0]!.click());
  expect(invoke).toHaveBeenLastCalledWith("open_link", { link: "releases" });
});

it("does not take a failure for the latest version", async () => {
  invoke.mockRejectedValue("no internet");
  await act(async () => buttons()[0]!.click());

  expect(container.textContent).toContain("no internet");
  expect(isShown((messages) => messages.settings.about.upToDate)).toBe(false);
  expect(buttons()[0]!.disabled).toBe(false);
});

it("shows an error when the browser does not open", async () => {
  invoke.mockRejectedValue("no browser");
  await act(async () => buttons()[1]!.click());

  expect(invoke).toHaveBeenCalledWith("open_link", { link: "repository" });
  expect(onError).toHaveBeenCalledWith("no browser");
});
