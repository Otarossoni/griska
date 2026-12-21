import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { RecordingPlayer } from "@/lib/use-player";
import { MiniPlayer } from "./MiniPlayer";

let root: Root;
let container: HTMLElement;
const player = {
  isPlaying: false,
  positionSeconds: 65,
  toggle: vi.fn(),
  seek: vi.fn(),
} as unknown as RecordingPlayer;

beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
  await act(async () =>
    root.render(
      <MiniPlayer player={player} levels={[0.5, 1]} durationSeconds={130} isLocked={false} />,
    ),
  );
});

afterEach(async () => {
  await act(async () => root.unmount());
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

it("shows the time and plays", async () => {
  expect(container.textContent).toContain("1:05");
  expect(container.textContent).toContain("2:10");

  await act(async () => container.querySelector<HTMLButtonElement>('button[aria-label="Play"]')!.click());
  expect(player.toggle).toHaveBeenCalledOnce();
});
