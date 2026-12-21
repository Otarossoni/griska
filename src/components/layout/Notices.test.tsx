import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { addNotice, SUCCESS_MS, type Notice } from "@/lib/notices";
import { Notices } from "./Notices";

let root: Root;
let container: HTMLElement;
const onDismiss = vi.fn();

const show = (notices: Notice[]) =>
  act(async () => root.render(<Notices notices={notices} onDismiss={onDismiss} />));

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  onDismiss.mockReset();
  container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

it("keeps only the last three", () => {
  let notices: Notice[] = [];
  for (const message of ["a", "b", "c", "d"]) notices = addNotice(notices, message, "problem");

  expect(notices.map(({ message }) => message)).toEqual(["b", "c", "d"]);
  expect(new Set(notices.map(({ id }) => id)).size).toBe(3);
});

it("shows each notice with a button to dismiss it", async () => {
  const notices = addNotice(addNotice([], "Salvo.", "success"), "Falhou.", "problem");
  await show(notices);

  expect(document.body.textContent).toContain("Salvo.");
  expect(document.body.textContent).toContain("Falhou.");
  const buttons = document.body.querySelectorAll('button[aria-label="Dismiss notice"]');
  expect(buttons).toHaveLength(2);

  await act(async () => (buttons[1] as HTMLButtonElement).click());
  expect(onDismiss).toHaveBeenCalledWith(notices[1]!.id);
});

it("lets a success go by itself, and keeps a problem", async () => {
  vi.useFakeTimers();
  const notices = addNotice(addNotice([], "Salvo.", "success"), "Falhou.", "problem");
  await show(notices);

  await act(async () => vi.advanceTimersByTime(SUCCESS_MS + 500));

  expect(onDismiss.mock.calls).toEqual([[notices[0]!.id]]);
});

it("names its region in the language of the app, and leaves F8 to the user", async () => {
  await show(addNotice([], "Salvo.", "success"));
  const region = document.body.querySelector("[role=region]")!;

  expect(region.getAttribute("aria-label")).toBe("Notices");

  await act(async () =>
    document.dispatchEvent(new KeyboardEvent("keydown", { key: "F8", code: "F8" })),
  );
  expect(document.activeElement).toBe(document.body);
});
