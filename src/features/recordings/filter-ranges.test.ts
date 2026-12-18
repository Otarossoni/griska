import { afterEach, describe, expect, it } from "vitest";
import { setLanguage } from "@/i18n/i18n";
import { formatDayRange, formatDurationRange, isInRange, sortRange } from "./filter-ranges";

const year = new Date().getFullYear();
const day = (month: number, date: number) =>
  `${year}-${String(month).padStart(2, "0")}-${String(date).padStart(2, "0")}`;

afterEach(() => setLanguage("pt-BR"));

describe("formatDayRange", () => {
  it("leaves the month out of the start in Portuguese", () => {
    setLanguage("pt-BR");
    expect(formatDayRange({ from: day(12, 1), to: day(12, 10) })).toBe("1 a 10 dez");
    expect(formatDayRange({ from: day(11, 28), to: day(12, 2) })).toBe("28 nov a 2 dez");
    expect(formatDayRange({ from: day(12, 1) })).toBe("Desde 1 dez");
    expect(formatDayRange({ to: day(12, 1) })).toBe("Até 1 dez");
  });

  it("keeps the month on both ends in English", () => {
    setLanguage("en");
    expect(formatDayRange({ from: day(12, 1), to: day(12, 10) })).toBe("Dec 1 to Dec 10");
    expect(formatDayRange({ from: day(12, 1) })).toBe("Since Dec 1");
    expect(formatDayRange({ to: day(12, 1) })).toBe("Up to Dec 1");
    expect(formatDayRange({ from: day(12, 5), to: day(12, 5) })).toBe("Dec 5");
  });

  it("gives nothing without limits", () => {
    expect(formatDayRange({})).toBeUndefined();
  });
});

describe("formatDurationRange", () => {
  it("writes a range of seconds in each language", () => {
    setLanguage("pt-BR");
    expect(formatDurationRange({ from: 300, to: 1200 })).toBe("5 a 20 min");
    expect(formatDurationRange({ from: 30, to: 154 })).toBe("30 s a 2 min 34 s");
    expect(formatDurationRange({ from: 60 })).toBe("1 min ou mais");
    setLanguage("en");
    expect(formatDurationRange({ from: 300, to: 1200 })).toBe("5 to 20 min");
    expect(formatDurationRange({ from: 10, to: 40 })).toBe("10 to 40 s");
    expect(formatDurationRange({ to: 3900 })).toBe("Up to 1 h 5 min");
    expect(formatDurationRange({ from: 60 })).toBe("1 min or more");
    setLanguage("ru");
    expect(formatDurationRange({ to: 3905 })).toBe("До 1 ч 5 мин 5 с");
  });
});

describe("ranges", () => {
  it("accept ends in the wrong order", () => {
    expect(sortRange({ from: 10, to: 2 })).toEqual({ from: 2, to: 10 });
    expect(isInRange(5, { from: 10, to: 2 })).toBe(true);
    expect(isInRange(11, { from: 10, to: 2 })).toBe(false);
  });
});
