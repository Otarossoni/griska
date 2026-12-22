/** The last folder of a path of any system, and where it is. */
export function splitPath(path: string): { name: string; parent: string } {
  const trimmed = path.replace(/[\\/]+$/, "");
  const cut = Math.max(trimmed.lastIndexOf("/"), trimmed.lastIndexOf("\\"));
  return { name: trimmed.slice(cut + 1) || path, parent: trimmed.slice(0, Math.max(cut, 0)) };
}
