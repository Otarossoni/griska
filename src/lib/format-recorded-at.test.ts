import { afterEach, describe, expect, it } from "vitest";
import { setLanguage } from "@/i18n/i18n";
import { formatDay, formatFullDate, formatRecordedAt } from "./format-recorded-at";

const now = new Date(2026, 11, 17, 18, 0);
const at = (day: number, hour: number, minute: number, year = 2026) =>
  new Date(year, 11, day, hour, minute).toISOString();
/** Some engines put a narrow space before AM and PM. */
const plain = (text: string) => text.replace(/\s/g, " ");

afterEach(() => setLanguage("pt-BR"));

describe("formatRecordedAt", () => {
  it("writes the day as it is said in Portuguese", () => {
    setLanguage("pt-BR");
    expect(formatRecordedAt(at(17, 9, 5), now)).toBe("Hoje, 09:05");
    expect(formatRecordedAt(at(16, 14, 30), now)).toBe("Ontem, 14:30");
    expect(formatRecordedAt(at(9, 14, 0), now)).toBe("9 dez, 14:00");
  });

  it("writes the day as it is said in English", () => {
    setLanguage("en");
    expect(plain(formatRecordedAt(at(17, 9, 5), now))).toBe("Today, 9:05 AM");
    expect(plain(formatRecordedAt(at(16, 14, 30), now))).toBe("Yesterday, 2:30 PM");
    expect(plain(formatRecordedAt(at(9, 14, 0), now))).toBe("Dec 9, 2:00 PM");
  });
});

describe("formatDay", () => {
  it("adds the year only when it is another one", () => {
    setLanguage("pt-BR");
    expect(formatDay(new Date(2025, 11, 9), now)).toBe("9 dez 2025");
    setLanguage("en");
    expect(formatDay(new Date(2025, 11, 9), now)).toBe("Dec 9, 2025");
    expect(formatDay(new Date(2026, 11, 9), now)).toBe("Dec 9");
  });
});

describe("formatFullDate", () => {
  it("follows the language", () => {
    setLanguage("pt-BR");
    expect(formatFullDate(at(16, 14, 30))).toBe("16 de dezembro de 2026 · 14:30");
    setLanguage("en");
    expect(plain(formatFullDate(at(16, 14, 30)))).toBe("December 16, 2026 · 2:30 PM");
  });
});
