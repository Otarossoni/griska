import { describe, expect, it } from "vitest";
import { isMetaKey, shortcutOf } from "./shortcut-keys";

const press = (key: string, code: string, held = "") => ({
  key,
  code,
  ctrlKey: held.includes("c"),
  altKey: held.includes("a"),
  shiftKey: held.includes("s"),
  metaKey: held.includes("m"),
});

describe("shortcutOf", () => {
  it("writes the modifiers in a fixed order", () => {
    expect(shortcutOf(press("R", "KeyR", "scam"), false)).toBe("Meta+Ctrl+Alt+Shift+R");
  });

  it("remembers the Meta key when the event does not say it", () => {
    expect(shortcutOf(press("r", "KeyR", "a"), true)).toBe("Meta+Alt+R");
    expect(isMetaKey(press("Super", "MetaLeft"))).toBe(true);
    expect(isMetaKey(press("m", "KeyM"))).toBe(false);
  });

  it("takes the letter written on the key, and its position without a Latin one", () => {
    expect(shortcutOf(press("a", "KeyQ", "c"), false)).toBe("Ctrl+A");
    expect(shortcutOf(press("к", "KeyR", "c"), false)).toBe("Ctrl+R");
    expect(shortcutOf(press("®", "KeyR", "ca"), false)).toBe("Ctrl+Alt+R");
  });

  it("refuses modifiers alone and keys used to type", () => {
    for (const event of [
      press("Control", "ControlLeft", "c"),
      press("r", "KeyR"),
      press("R", "KeyR", "s"),
      press(" ", "Space"),
      press("!", "Digit1", "cs"),
      press("ç", "Semicolon", "c"),
    ])
      expect(shortcutOf(event, false)).toBeUndefined();
  });

  it("accepts function keys alone", () => {
    expect(shortcutOf(press("F9", "F9"), false)).toBe("F9");
    expect(shortcutOf(press("PageUp", "PageUp", "m"), false)).toBe("Meta+PageUp");
  });
});
