import { afterEach, describe, expect, it } from "vitest";
import { setLanguage } from "@/i18n/i18n";
import { formatDayInput, parseDayInput } from "./day";

const now = new Date(2026, 11, 17);

afterEach(() => setLanguage("pt-BR"));

describe("a typed day in Portuguese", () => {
  it("puts the day first", () => {
    setLanguage("pt-BR");
    expect(formatDayInput("2026-12-09")).toBe("09/12/2026");
    expect(parseDayInput("9/12/2026", now)).toBe("2026-12-09");
    expect(parseDayInput("9/12/26", now)).toBe("2026-12-09");
    expect(parseDayInput("9/12", now)).toBe("2026-12-09");
  });

  it("refuses a day that does not exist", () => {
    setLanguage("pt-BR");
    expect(parseDayInput("31/02/2026", now)).toBeUndefined();
    expect(parseDayInput("12/31/2026", now)).toBeUndefined();
  });
});

describe("a typed day in English", () => {
  it("puts the month first", () => {
    setLanguage("en");
    expect(formatDayInput("2026-12-09")).toBe("12/09/2026");
    expect(parseDayInput("12/9/2026", now)).toBe("2026-12-09");
    expect(parseDayInput("12/31", now)).toBe("2026-12-31");
  });

  it("refuses a day that does not exist", () => {
    setLanguage("en");
    expect(parseDayInput("31/12/2026", now)).toBeUndefined();
    expect(parseDayInput("2/30/2026", now)).toBeUndefined();
  });

  it("reads back what it wrote", () => {
    setLanguage("en");
    expect(parseDayInput(formatDayInput("2026-03-04"), now)).toBe("2026-03-04");
  });
});

describe("a typed day in German", () => {
  it("writes dots and reads any separator", () => {
    setLanguage("de");
    expect(formatDayInput("2026-12-09")).toBe("09.12.2026");
    expect(parseDayInput("9.12.2026", now)).toBe("2026-12-09");
    expect(parseDayInput("9.12.", now)).toBe("2026-12-09");
    expect(parseDayInput("9/12/26", now)).toBe("2026-12-09");
    expect(parseDayInput("9-12", now)).toBe("2026-12-09");
  });

  it("reads back what it wrote", () => {
    setLanguage("de");
    expect(parseDayInput(formatDayInput("2026-03-04"), now)).toBe("2026-03-04");
  });
});
