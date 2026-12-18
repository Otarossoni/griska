import { describe, expect, it } from "vitest";
import { isLanguage, languageFromTag, languageNames, languages } from "./languages";

describe("languageFromTag", () => {
  it("reads the tags of every system", () => {
    expect(languageFromTag("pt-BR")).toBe("pt-BR");
    expect(languageFromTag("pt-PT")).toBe("pt-BR");
    expect(languageFromTag("pt_BR.UTF-8")).toBe("pt-BR");
    expect(languageFromTag("en-US")).toBe("en");
    expect(languageFromTag("EN")).toBe("en");
    expect(languageFromTag("de-AT")).toBe("de");
    expect(languageFromTag("es-MX")).toBe("es");
    expect(languageFromTag("fr-CA")).toBe("fr");
    expect(languageFromTag("it-IT")).toBe("it");
    expect(languageFromTag("ru_RU.UTF-8")).toBe("ru");
  });

  it("gives nothing for a language the app does not have", () => {
    expect(languageFromTag("ja-JP")).toBeUndefined();
    expect(languageFromTag("")).toBeUndefined();
  });
});

describe("languages", () => {
  it("each one has a name", () => {
    for (const language of languages) expect(languageNames[language]).toBeTruthy();
  });

  it("knows only its own", () => {
    expect(isLanguage("en")).toBe(true);
    expect(isLanguage("system")).toBe(false);
    expect(isLanguage(null)).toBe(false);
  });
});
