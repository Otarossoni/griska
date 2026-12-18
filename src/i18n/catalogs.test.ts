import { describe, expect, it } from "vitest";
import { de } from "./locales/de";
import { en } from "./locales/en";
import { es } from "./locales/es";
import { fr } from "./locales/fr";
import { it as italian } from "./locales/it";
import { ptBR } from "./locales/pt-BR";
import { ru } from "./locales/ru";

const others = { en, de, es, fr, it: italian, ru };

/** Every path of a catalog, with the kind of what is there. */
function shape(value: unknown, path = ""): string[] {
  if (typeof value !== "object" || value === null) return [`${path}: ${typeof value}`];
  return Object.entries(value).flatMap(([key, child]) => shape(child, `${path}.${key}`));
}

/** Texts and templates, filled with a sample value that works as a text and as a number. */
function texts(value: unknown): string[] {
  if (typeof value === "string") return [value];
  if (typeof value === "function") return [String(value("2", "2", "2"))];
  if (typeof value !== "object" || value === null) return [];
  return Object.values(value).flatMap(texts);
}

describe("catalogs", () => {
  it("have the same texts in the same places", () => {
    for (const catalog of Object.values(others)) expect(shape(catalog)).toEqual(shape(ptBR));
  });

  it("have no empty text", () => {
    for (const catalog of [ptBR, ...Object.values(others)]) {
      for (const text of texts(catalog)) expect(text.trim()).not.toBe("");
    }
  });

  it("put the date fields in the order of their placeholder", () => {
    expect(ptBR.formats.datePlaceholder.startsWith("dd")).toBe(ptBR.formats.dateOrder === "dmy");
    expect(en.formats.datePlaceholder.startsWith("mm")).toBe(en.formats.dateOrder === "mdy");
  });

  it("write the placeholder with their own separator", () => {
    for (const { formats } of [ptBR, ...Object.values(others)]) {
      const fields = formats.datePlaceholder.split(formats.dateSeparator);
      expect(fields.map((field) => field.length)).toEqual([2, 2, 4]);
    }
  });
});

describe("Russian", () => {
  it("uses the three forms of a count", () => {
    expect([1, 3, 5, 11, 12, 21, 22, 111].map(ru.formats.words)).toEqual([
      "1 слово",
      "3 слова",
      "5 слов",
      "11 слов",
      "12 слов",
      "21 слово",
      "22 слова",
      "111 слов",
    ]);
  });
});
