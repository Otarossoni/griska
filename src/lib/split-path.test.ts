import { expect, it } from "vitest";
import { splitPath } from "./split-path";

it("splits the paths of every system", () => {
  expect(splitPath("/home/ana/My notes")).toEqual({ name: "My notes", parent: "/home/ana" });
  expect(splitPath("/home/ana/Notes/")).toEqual({ name: "Notes", parent: "/home/ana" });
  expect(splitPath("C:\\Users\\Ana\\Notes")).toEqual({ name: "Notes", parent: "C:\\Users\\Ana" });
  expect(splitPath("/notes")).toEqual({ name: "notes", parent: "" });
  expect(splitPath("/")).toEqual({ name: "/", parent: "" });
});
