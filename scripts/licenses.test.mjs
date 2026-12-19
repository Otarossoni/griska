import { expect, it } from "vitest";
import list from "../src/features/settings/licenses.json";
import { lockHash } from "./lock-hash.mjs";

it("has the dependencies in use", () => {
  expect(list.lockHash, "Run `pnpm licenses:update`").toBe(lockHash(process.cwd()));
});

it("has a license and a text for every item", () => {
  for (const { name, license, texts } of [...list.featured, ...list.others]) {
    expect(license, name).toBeTruthy();
    expect(texts.length, name).toBeGreaterThan(0);
    for (const index of texts) expect(list.texts[index]?.trim(), name).toBeTruthy();
  }
});
