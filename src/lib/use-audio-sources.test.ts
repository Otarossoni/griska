import { describe, expect, it, vi } from "vitest";
import { describeReadiness } from "./describe-readiness";
import { audioSource, requestedDevices, withTemporaryChoice } from "./use-audio-sources";

const headset = { id: "headset", name: "Headset", isDefault: false };
const builtIn = { id: "built-in", name: "Built-in", isDefault: true };
const choose = () => {};

describe("audioSource", () => {
  it("uses the saved device", () => {
    const source = audioSource([builtIn, headset], { chosenId: "headset", choose });
    expect(source.selected).toBe(headset);
    expect(source.isFollowingDefault).toBe(false);
  });

  it("falls back to the default while the saved device is unplugged", () => {
    const source = audioSource([builtIn], { chosenId: "headset", choose });
    expect(source.selected).toBe(builtIn);
    expect(source.isFollowingDefault).toBe(true);
  });

  it("tells when another device takes the place of the saved one", () => {
    const isReplacing = (devices: (typeof headset)[] | undefined, chosenId: string | null) =>
      audioSource(devices, { chosenId, choose }).isReplacingSaved;
    expect(isReplacing([builtIn], "headset")).toBe(true);
    expect(isReplacing([builtIn, headset], "headset")).toBe(false);
    expect(isReplacing([builtIn], null)).toBe(false);
    expect(isReplacing([], "headset")).toBe(false);
    expect(isReplacing(undefined, "headset")).toBe(false);
  });

  it("has no device in use before the settings load", () => {
    const source = audioSource([builtIn, headset], { chosenId: undefined, choose });
    expect(source.isLoading).toBe(true);
    expect(source.selected).toBeUndefined();
  });

  it("saves the choice, and null to follow the default", () => {
    const save = vi.fn();
    const source = audioSource([builtIn, headset], { chosenId: null, choose: save });
    source.select("headset");
    source.followDefault();
    expect(save.mock.calls).toEqual([["headset"], [null]]);
  });
});

describe("withTemporaryChoice", () => {
  const saved = audioSource([builtIn, headset], { chosenId: "headset", choose });

  it("takes the default from the settings, and not from the system", () => {
    const source = withTemporaryChoice(saved, undefined, choose);
    expect(source.defaultDevice).toBe(headset);
    expect(source.isSystemDefault).toBe(false);
    expect(source.selected).toBe(headset);
    expect(source.isFollowingDefault).toBe(true);
  });

  it("uses another device without changing the default", () => {
    const source = withTemporaryChoice(saved, "built-in", choose);
    expect(source.selected).toBe(builtIn);
    expect(source.defaultDevice).toBe(headset);
    expect(source.isFollowingDefault).toBe(false);
  });

  it("names the default of the system when the settings follow it", () => {
    const followed = audioSource([builtIn, headset], { chosenId: null, choose });
    const source = withTemporaryChoice(followed, undefined, choose);
    expect(source.defaultDevice).toBe(builtIn);
    expect(source.isSystemDefault).toBe(true);
  });
});

describe("a source that is off", () => {
  const system = audioSource([builtIn], { chosenId: null, choose, isOff: true });

  it("is not recorded", () => {
    const microphone = audioSource([headset], { chosenId: null, choose });
    expect(requestedDevices({ microphone, system })).toEqual({
      microphoneId: "headset",
      systemId: undefined,
    });
  });

  it("is not missed, unless there is no microphone either", () => {
    const headline = (devices: (typeof headset)[]) =>
      describeReadiness({ microphone: audioSource(devices, { chosenId: null, choose }), system })
        .headline;
    const on = { ...system, isOff: false };
    const all = describeReadiness({ microphone: on, system: on }).headline;
    expect(headline([headset])).toBe(all);
    expect(headline([])).not.toBe(all);
  });
});
