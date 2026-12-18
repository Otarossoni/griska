// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from "vitest";

const root = document.documentElement;

/** The module remembers the current theme, so each test loads its own. */
async function loadTheme() {
  vi.resetModules();
  return import("./theme");
}

beforeEach(() => localStorage.clear());

describe("theme", () => {
  it.each([
    ["obsidian", "dark"],
    ["dark", "dark"],
    ["graphite", "dark"],
    ["light", "light"],
  ] as const)("paints and remembers %s", async (theme, colorScheme) => {
    const { applyTheme, storedTheme } = await loadTheme();

    applyTheme(theme);

    expect(root.dataset.theme).toBe(theme);
    expect(root.style.colorScheme).toBe(colorScheme);
    expect(storedTheme()).toBe(theme);
  });

  it("follows the system when nothing valid is stored", async () => {
    const { storedTheme } = await loadTheme();
    expect(storedTheme()).toBe("system");

    localStorage.setItem("griska.theme", "sepia");
    expect(storedTheme()).toBe("system");
  });

  it.each([
    [true, "light"],
    [false, "dark"],
  ])("follows the system between light and dark only", async (matches, expected) => {
    vi.spyOn(window, "matchMedia").mockReturnValue({
      matches,
      addEventListener: () => {},
      removeEventListener: () => {},
    } as unknown as MediaQueryList);
    const { applyTheme } = await loadTheme();

    applyTheme("system");

    expect(root.dataset.theme).toBe(expected);
  });
});
