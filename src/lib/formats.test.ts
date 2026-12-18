import { afterEach, describe, expect, it } from "vitest";
import { setLanguage } from "@/i18n/i18n";
import { countWords } from "./count-words";
import { formatBytes } from "./format-bytes";

afterEach(() => setLanguage("pt-BR"));

describe("countWords", () => {
  it("counts in each language", () => {
    setLanguage("pt-BR");
    expect(countWords("uma")).toBe("1 palavra");
    expect(countWords("  duas   palavras ")).toBe("2 palavras");
    setLanguage("en");
    expect(countWords("one")).toBe("1 word");
    expect(countWords("")).toBe("0 words");
  });
});

describe("formatBytes", () => {
  it("uses the separator of the language", () => {
    const bytes = 149.6 * 1024 ** 3;
    setLanguage("pt-BR");
    expect(formatBytes(bytes)).toBe("149,6 GB");
    setLanguage("en");
    expect(formatBytes(bytes)).toBe("149.6 GB");
    expect(formatBytes(512)).toBe("512 B");
  });

  it("uses the units of the language", () => {
    setLanguage("fr");
    expect(formatBytes(512)).toBe("512 o");
    expect(formatBytes(2 * 1024 ** 3)).toBe("2 Go");
    setLanguage("ru");
    expect(formatBytes(2 * 1024 ** 3)).toBe("2 ГБ");
  });
});
