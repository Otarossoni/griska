import { describe, expect, it } from "vitest";
import { en } from "./locales/en";
import { ptBR } from "./locales/pt-BR";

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
    expect(shape(en)).toEqual(shape(ptBR));
  });

  it("have no empty text", () => {
    for (const catalog of [ptBR, en]) {
      for (const text of texts(catalog)) expect(text.trim()).not.toBe("");
    }
  });

  it("put the date fields in the order of their placeholder", () => {
    expect(ptBR.formats.datePlaceholder.startsWith("dd")).toBe(ptBR.formats.dateOrder === "dmy");
    expect(en.formats.datePlaceholder.startsWith("mm")).toBe(en.formats.dateOrder === "mdy");
  });
});
