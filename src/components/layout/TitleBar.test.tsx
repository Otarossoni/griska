import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import config from "../../../src-tauri/tauri.conf.json";
import macConfig from "../../../src-tauri/tauri.macos.conf.json";
import { TitleBar } from "./TitleBar";

let root: Root;

async function labelsOn(userAgent: string) {
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue(userAgent);
  await act(async () => root.render(<TitleBar isSidebarExpanded onToggleSidebar={() => {}} />));
  return [...document.querySelectorAll("button")].map((button) => button.getAttribute("aria-label"));
}

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  root = createRoot(document.body.appendChild(document.createElement("div")));
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

it.each([
  "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko)",
  "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko)",
])("has its own window buttons on %s", async (userAgent) => {
  expect(await labelsOn(userAgent)).toEqual([
    "Collapse sidebar",
    "Minimize",
    "Maximize or restore",
    "Close",
  ]);
});

it("leaves the window buttons to macOS", async () => {
  const userAgent = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15";
  expect(await labelsOn(userAgent)).toEqual(["Collapse sidebar"]);
});

it("changes only the title bar in the window of macOS", () => {
  // The list of windows replaces the whole list of the other file.
  expect(macConfig.app.windows).toEqual([
    { ...config.app.windows[0], decorations: true, titleBarStyle: "Overlay", hiddenTitle: true },
  ]);
});
