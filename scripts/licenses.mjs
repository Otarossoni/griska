// Writes the list of licenses that the app shows. Run it with `pnpm licenses:update` when a
// dependency changes. It needs the packages of every system, which Cargo downloads if missing.
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { lockHash } from "./lock-hash.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const output = join(root, "src/features/settings/licenses.json");
const targets = ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc", "aarch64-apple-darwin"];

/** Not in any list of dependencies. The two of `featured` come first on the screen. */
const featured = [
  { name: "Griska", version: "", license: "GPL-3.0-or-later", file: "LICENSE" },
  {
    name: "Parakeet TDT 0.6B v3 (NVIDIA)",
    version: "",
    license: "CC-BY-4.0",
    file: "scripts/licenses/CC-BY-4.0.txt",
    note:
      "Parakeet TDT 0.6B v3, by NVIDIA.\n" +
      "https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3\n\n" +
      "Changes: converted to ONNX and quantized to int8 by istupakov.\n" +
      "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx",
  },
];
const manual = [
  // Downloaded already compiled by `ort-sys`. Its version is in build/download/dist.txt there.
  {
    name: "ONNX Runtime",
    version: "1.24.2",
    license: "MIT",
    file: "scripts/licenses/onnxruntime.txt",
  },
  // Copied from the system into the AppImage. The other packages use the ones already installed.
  {
    name: "WebKitGTK, GTK, GLib",
    version: "",
    license: "LGPL-2.1-or-later",
    file: "scripts/licenses/LGPL-2.1.txt",
    note:
      "The AppImage includes these libraries and others that they use, as packaged by Ubuntu 24.04, " +
      "without changes. Their source code is at https://packages.ubuntu.com/source/noble/.",
  },
];

const run = (command, args) =>
  execFileSync(command, args, { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 });

/** The text of every file about the license in a package. */
function packageTexts(dir) {
  return readdirSync(dir, { withFileTypes: true })
    .filter((entry) => entry.isFile() && /^(un)?licen[cs]e|^copying|^notice/i.test(entry.name))
    .map((entry) => entry.name)
    .sort()
    .map((name) => readFileSync(join(dir, name), "utf8"));
}

function rustPackages() {
  const manifest = ["--manifest-path", "src-tauri/Cargo.toml", "--locked"];
  const used = new Set();
  for (const target of targets) {
    // Only what goes into the app: no tests, build scripts or macros.
    const edges = ["-e", "normal,no-proc-macro", "--target", target];
    const tree = run("cargo", ["tree", ...manifest, ...edges, "--prefix", "none", "-f", "{p}"]);
    for (const line of tree.split("\n").filter(Boolean)) {
      const [name, version] = line.split(" ");
      used.add(`${name} ${version.slice(1)}`);
    }
  }
  const { packages } = JSON.parse(run("cargo", ["metadata", ...manifest, "--format-version", "1"]));
  return packages
    .filter(({ name, version }) => name !== "griska" && used.delete(`${name} ${version}`))
    .map(({ name, version, license, manifest_path }) => ({
      name,
      version,
      // Some old packages separate the options with a bar.
      license: license?.replace(/\s*\/\s*/g, " OR "),
      dir: dirname(manifest_path),
    }));
}

function interfacePackages() {
  const groups = JSON.parse(run("pnpm", ["licenses", "list", "--prod", "--json"]));
  return Object.entries(groups).flatMap(([license, packages]) =>
    packages.flatMap(({ name, versions, paths }) =>
      versions.map((version, index) => ({ name, version, license, dir: paths[index] })),
    ),
  );
}

const texts = [];
const positions = new Map();

/** Position of a text in `texts`, where equal ones are kept once. */
function keep(text) {
  const clean = text.replaceAll("\r\n", "\n").replace(/[ \t]+$/gm, "").replace(/^\n+|\s+$/g, "");
  if (!positions.has(clean)) positions.set(clean, texts.push(clean) - 1);
  return positions.get(clean);
}

const problems = [];

function fromFile({ name, version, license, file, note }) {
  const text = readFileSync(join(root, file), "utf8");
  return { name, version, license, texts: [note, text].filter(Boolean).map(keep) };
}

function fromPackage({ name, version, license, dir }) {
  let found = packageTexts(dir);
  // For a package that comes without it. The ones of objc2 are from the same project.
  const project = /^(objc2-.+|block2|dispatch2)$/.test(name) ? "objc2" : name.replaceAll("/", "__");
  const added = join(root, "scripts/licenses", `${project}.txt`);
  if (found.length === 0 && existsSync(added)) found = [readFileSync(added, "utf8")];
  if (!license || license === "Unknown") problems.push(`${name} ${version}: unknown license`);
  if (found.length === 0) problems.push(`${name} ${version}: no text, add ${added}`);
  return { name, version, license, texts: found.map(keep) };
}

const first = featured.map(fromFile);
const others = [
  ...manual.map(fromFile),
  ...[...rustPackages(), ...interfacePackages()].map(fromPackage),
].sort((a, b) => a.name.localeCompare(b.name, "en") || a.version.localeCompare(b.version, "en"));

if (problems.length > 0) {
  console.error(problems.join("\n"));
  process.exit(1);
}
const list = { lockHash: lockHash(root), featured: first, others, texts };
writeFileSync(output, `${JSON.stringify(list, null, 1)}\n`);
console.log(`${others.length + first.length} items, ${texts.length} texts`);
