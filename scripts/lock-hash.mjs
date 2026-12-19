import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

/**
 * Changes with any dependency, but not with the version of Griska, which is also in the lock file
 * of Cargo. `root` is the folder of the repository.
 */
export function lockHash(root) {
  const read = (path) => readFileSync(`${root}/${path}`, "utf8").replaceAll("\r\n", "\n");
  const cargo = read("src-tauri/Cargo.lock").replace(/(name = "griska"\nversion = )".*"/, "$1");
  return createHash("sha256").update(cargo).update(read("pnpm-lock.yaml")).digest("hex");
}
