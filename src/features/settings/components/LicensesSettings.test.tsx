import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("../licenses.json", () => ({
  default: {
    featured: [{ name: "Griska", version: "", license: "GPL-3.0-or-later", texts: [0] }],
    others: [
      { name: "react", version: "19.0.0", license: "MIT", texts: [1, 2] },
      { name: "tauri", version: "2.0.0", license: "MIT", texts: [1] },
    ],
    texts: ["The GPL", "The MIT", "A notice"],
  },
}));

import { LicensesSettings } from "./LicensesSettings";

let root: Root;
let container: HTMLElement;

const names = () => [...container.querySelectorAll("li")].map((item) => item.textContent);

async function search(text: string) {
  const input = container.querySelector("input")!;
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, text);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
}

beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
  await act(async () => root.render(<LicensesSettings />));
  await vi.waitFor(async () => {
    await act(async () => {});
    expect(container.querySelector("input")).not.toBeNull();
  });
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

it("searches the libraries and keeps the featured items", async () => {
  expect(names()).toHaveLength(3);
  await search(" TAU ");
  expect(names()).toEqual(["Griska GPL-3.0-or-later", "tauri 2.0.0MIT"]);

  await search("nothing");
  expect(names()).toHaveLength(1);
  expect(container.querySelector("[role=status]")).not.toBeNull();
});

it("opens every text of an item", async () => {
  await act(async () => container.querySelectorAll("li button")[1]!.dispatchEvent(
    new MouseEvent("click", { bubbles: true }),
  ));

  const dialog = document.querySelector("[role=dialog]")!;
  expect([...dialog.querySelectorAll("pre")].map((text) => text.textContent)).toEqual([
    "The MIT",
    "A notice",
  ]);
});
