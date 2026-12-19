import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true, invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));

import { usePlayer, type RecordingPlayer } from "./use-player";

let root: Root;
let player: RecordingPlayer;
const onError = vi.fn();

function Probe() {
  player = usePlayer("a", onError);
  return null;
}

beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  invoke.mockReset().mockResolvedValue(undefined);
  onError.mockReset();
  root = createRoot(document.createElement("div"));
  await act(async () => root.render(<Probe />));
});

afterEach(async () => {
  await act(async () => root.unmount());
  vi.unstubAllGlobals();
});

it("loads once, jumps and then plays", async () => {
  await act(async () => player.playFrom(12.5));

  expect(invoke.mock.calls).toEqual([
    ["player_load", { id: "a" }],
    ["player_seek", { seconds: 12.5 }],
    ["player_play"],
  ]);
});

it("does not play when the recording cannot be loaded", async () => {
  invoke.mockRejectedValueOnce("busy");
  await act(async () => player.playFrom(12.5));

  expect(invoke).toHaveBeenCalledTimes(1);
  expect(onError).toHaveBeenCalledWith("busy");
});
