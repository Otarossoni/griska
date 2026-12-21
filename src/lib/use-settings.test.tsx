import { act } from "react";
import { createRoot } from "react-dom/client";
import { beforeEach, describe, expect, it, vi } from "vitest";

const { invoke, handlers } = vi.hoisted(() => ({
  invoke: vi.fn(),
  handlers: new Map<string, (event: { payload: unknown }) => void>(),
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: async (name: string, handler: (event: { payload: unknown }) => void) => {
    handlers.set(name, handler);
    return () => {};
  },
}));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true, invoke }));
vi.mock("./theme", () => ({ applyTheme: () => {}, storedTheme: () => "dark" }));

import { useSettings, type Settings } from "./use-settings";

const stored = { audioFormat: "flac", transcription: "manual", theme: "dark" } as Settings;

/** Answers for each save, in order. Without one, it works. */
async function mount(saves: (() => Promise<void>)[] = []) {
  const files: Settings[] = [];
  const onError = vi.fn();
  invoke.mockImplementation(async (command: string, args?: { settings: Settings }) => {
    if (command === "get_settings") return stored;
    await saves.shift()?.();
    if (args) files.push(args.settings);
  });
  let hook!: ReturnType<typeof useSettings>;
  function Probe() {
    hook = useSettings(onError);
    return null;
  }
  await act(async () => createRoot(document.createElement("div")).render(<Probe />));
  return { files, onError, current: () => hook };
}

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  invoke.mockReset();
});

describe("useSettings", () => {
  it("keeps both of two changes made before a render", async () => {
    const { files, current } = await mount();
    const { save } = current();
    await act(async () => {
      save({ audioFormat: "wav" });
      save({ transcription: "automatic" });
    });
    const expected = { ...stored, audioFormat: "wav", transcription: "automatic" };
    expect(files.at(-1)).toEqual(expected);
    expect(current().settings).toEqual(expected);
  });

  it("ends with the last change, even if an earlier save is slow", async () => {
    const slow = () => new Promise<void>((resolve) => setTimeout(resolve, 20));
    const { files, current } = await mount([slow]);
    await act(async () => current().save({ audioFormat: "wav" }));
    await act(async () => current().save({ audioFormat: "flac" }));
    await act(async () => void (await new Promise((resolve) => setTimeout(resolve, 40))));
    expect(files.at(-1)?.audioFormat).toBe("flac");
  });

  it("goes back to what is saved after a failure, and can save again", async () => {
    const { files, onError, current } = await mount([() => Promise.reject("disk")]);
    await act(async () => current().save({ audioFormat: "wav" }));
    expect(current().settings).toEqual(stored);
    expect(onError).toHaveBeenCalledWith("disk");
    await act(async () => current().save({ transcription: "automatic" }));
    expect(files).toEqual([{ ...stored, transcription: "automatic" }]);
  });

  it("turns the shortcuts off when the system refuses them in a new installation", async () => {
    const { files } = await mount();
    await act(async () => handlers.get("shortcuts-refused")?.({ payload: null }));
    expect(files).toEqual([{ ...stored, shortcuts: false }]);
  });
});
