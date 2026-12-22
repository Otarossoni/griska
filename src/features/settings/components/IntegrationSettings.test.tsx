import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true, invoke }));

import type { Settings } from "@/lib/use-settings";
import { IntegrationSettings } from "./IntegrationSettings";

let root: Root;
let container: HTMLElement;
const save = vi.fn();
const onError = vi.fn();

/** What each command gives. An `Error` makes it fail. */
async function show(changes: Partial<Settings>, answers: Record<string, unknown> = {}) {
  invoke.mockImplementation(async (command: string) => {
    const answer = answers[command];
    if (answer instanceof Error) throw answer.message;
    return answer ?? (command === "list_obsidian_vaults" ? [] : null);
  });
  const settings = {
    obsidianVault: null,
    obsidianFolder: "Griska",
    obsidianAuto: true,
    ...changes,
  } as Settings;
  await act(async () =>
    root.render(<IntegrationSettings settings={settings} save={save} onError={onError} />),
  );
}

const button = (text: string) =>
  [...document.querySelectorAll("button")].find(
    (element) => element.textContent === text || element.getAttribute("aria-label") === text,
  )!;
const click = (text: string) => act(async () => button(text).click());
const dialog = () => document.querySelector("[role=dialog]");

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

it("connects a vault that was found", async () => {
  await show({}, { list_obsidian_vaults: ["/home/ana/Notes"] });

  await click("Connect");
  await click("/home/ana/Notes");

  expect(save).toHaveBeenCalledWith({ obsidianVault: "/home/ana/Notes", obsidianFolder: "Griska" });
});

it("offers another folder besides the vaults that were found", async () => {
  await show({}, { list_obsidian_vaults: ["/v"], choose_obsidian_vault: "/w" });

  await click("Connect");
  await click("Choose another folder");

  expect(save).toHaveBeenCalledWith({ obsidianVault: "/w", obsidianFolder: "Griska" });
});

it("asks for the folder when no vault was found", async () => {
  await show({}, { choose_obsidian_vault: "/v" });

  await click("Connect");
  expect(dialog()!.textContent).toContain("No vault was found.");
  await click("Choose another folder");

  expect(save).toHaveBeenCalledWith({ obsidianVault: "/v", obsidianFolder: "Griska" });
});

it("changes nothing when the user gives up", async () => {
  await show({});

  await click("Connect");
  await click("Choose another folder");

  expect(invoke).toHaveBeenCalledWith("choose_obsidian_vault", undefined);
  expect(save).not.toHaveBeenCalled();
  expect(onError).not.toHaveBeenCalled();
});

it("reports a folder that is not a vault", async () => {
  await show({}, { choose_obsidian_vault: new Error("not a vault") });

  await click("Connect");
  await click("Choose another folder");

  expect(save).not.toHaveBeenCalled();
  expect(onError).toHaveBeenCalledWith("not a vault");
});

it("shows what is connected, and disconnects", async () => {
  await show({ obsidianVault: "/v", obsidianFolder: "Work/Meetings" });
  expect(container.textContent).toContain("/v");
  expect(container.textContent).toContain("Work/Meetings");

  await click("Disconnect");

  expect(save).toHaveBeenCalledWith({ obsidianVault: null });
});

it("forgets the folder of the other vault", async () => {
  await show(
    { obsidianVault: "/v", obsidianFolder: "Work" },
    { list_obsidian_vaults: ["/v", "/w"] },
  );

  await click("Change");
  await click("/w");

  expect(save).toHaveBeenCalledWith({ obsidianVault: "/w", obsidianFolder: "Griska" });
});

it("keeps the folder when the same vault is picked", async () => {
  await show(
    { obsidianVault: "/v", obsidianFolder: "Work" },
    { list_obsidian_vaults: ["/v", "/w"] },
  );

  await click("Change");
  expect(button("/v").getAttribute("aria-current")).toBe("true");
  await click("/v");

  expect(dialog()).toBeNull();
  expect(save).not.toHaveBeenCalled();
});

it("chooses the folder of the notes", async () => {
  await show({ obsidianVault: "/v" }, { choose_obsidian_folder: "Work" });

  await click("Choose");

  expect(invoke).toHaveBeenCalledWith("choose_obsidian_folder", { vault: "/v" });
  expect(save).toHaveBeenCalledWith({ obsidianFolder: "Work" });
});

it("turns the automatic notes off", async () => {
  await show({ obsidianVault: "/v" });

  await click("Send automatically");

  expect(save).toHaveBeenCalledWith({ obsidianAuto: false });
});

it("chooses a file as the template, and goes back to the default", async () => {
  await show({ obsidianVault: "/v" }, { choose_obsidian_template: "/v/T/Meeting.md" });
  expect(container.textContent).toContain("Griska default");

  await click("Choose file");
  expect(invoke).toHaveBeenCalledWith("choose_obsidian_template", { vault: "/v" });
  expect(save).toHaveBeenCalledWith({ obsidianTemplate: "/v/T/Meeting.md" });

  await show({ obsidianVault: "/v", obsidianTemplate: "/v/T/Meeting.md" });
  expect(container.textContent).toContain("Meeting.md");
  await click("Use default");
  expect(save).toHaveBeenCalledWith({ obsidianTemplate: null });
});

it("explains the tags and the cloud only when asked to", async () => {
  await show({ obsidianVault: "/v" });
  expect(document.body.textContent).not.toContain("{{transcript}}");
  expect(document.body.textContent).not.toContain("syncs with the cloud");

  await click("Template tags");
  expect(dialog()!.textContent).toContain("{{transcript}}");
  await click("Template tags");
  await click("Vault and cloud");
  expect(dialog()!.textContent).toContain("syncs with the cloud");
});
