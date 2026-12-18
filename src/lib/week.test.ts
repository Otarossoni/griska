import { describe, expect, it } from "vitest";
import { firstWeekdayOf } from "./week";

describe("firstWeekdayOf", () => {
  it("follows the country, not the language", () => {
    expect(firstWeekdayOf("MX", "es")).toBe(0);
    expect(firstWeekdayOf("ES", "es")).toBe(1);
    expect(firstWeekdayOf("US", "en")).toBe(0);
    expect(firstWeekdayOf("GB", "en")).toBe(1);
    expect(firstWeekdayOf("BR", "de")).toBe(0);
    expect(firstWeekdayOf("EG", "en")).toBe(6);
  });

  it("uses the language without a country", () => {
    expect(firstWeekdayOf(undefined, "pt-BR")).toBe(0);
    expect(firstWeekdayOf(undefined, "ru")).toBe(1);
  });
});
