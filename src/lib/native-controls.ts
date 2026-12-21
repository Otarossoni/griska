/**
 * Whether the system draws the buttons that close, minimize and maximize the window. Only macOS, as
 * set in src-tauri/tauri.macos.conf.json.
 */
export function hasNativeControls(): boolean {
  return navigator.userAgent.includes("Macintosh");
}
