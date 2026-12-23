/** Keys that are not a letter, a digit or F1 to F24. The same names as in src-tauri/src/shortcuts/trigger.rs. */
const namedKeys: Record<string, string> = {
  Space: "Space",
  Insert: "Insert",
  Delete: "Delete",
  Pause: "Pause",
  Home: "Home",
  End: "End",
  ArrowLeft: "Left",
  ArrowUp: "Up",
  ArrowRight: "Right",
  ArrowDown: "Down",
  PageUp: "PageUp",
  PageDown: "PageDown",
};

/** Names the modifiers of a text as the keyboards of this system do: on macOS, with symbols. */
export function nameModifiers(text: string): string {
  if (!navigator.userAgent.includes("Macintosh")) return text;
  return text
    .replace(/\b(Ctrl|Strg)\b/g, "⌃")
    .replace(/\bAlt\b/g, "⌥")
    .replace(/\bMeta\b/g, "⌘");
}

type KeyPress = Pick<KeyboardEvent, "key" | "code" | "ctrlKey" | "altKey" | "shiftKey" | "metaKey">;

/** Linux calls it by several names, and may not say in the other keys that it is held. */
export const isMetaKey = ({ key, code }: Pick<KeyPress, "key" | "code">): boolean =>
  ["Meta", "Super", "Hyper", "OS"].includes(key) || /^(Meta|OS)(Left|Right)$/.test(code);

/** Whether it only makes a shortcut with another key. Shift alone is left out, because it types. */
export const isModifier = (event: Pick<KeyPress, "key" | "code">): boolean =>
  ["Control", "Alt", "AltGraph"].includes(event.key) || isMetaKey(event);

/**
 * The keys of a global shortcut, as in `Meta+Alt+R`. `undefined` while only modifiers are held, or
 * for keys that would get in the way of typing. The letter is the one written on the key.
 */
export function shortcutOf(event: KeyPress, isMetaHeld: boolean): string | undefined {
  const key = keyOf(event);
  if (!key) return undefined;
  const hasMeta = event.metaKey || isMetaHeld;
  const isSafe =
    hasMeta || event.ctrlKey || event.altKey || /^F\d/.test(key) || key === "Pause";
  // With Shift, a digit is another character, which changes with the layout.
  if (!isSafe || (event.shiftKey && /^\d$/.test(key))) return undefined;
  return [
    hasMeta && "Meta",
    event.ctrlKey && "Ctrl",
    event.altKey && "Alt",
    event.shiftKey && "Shift",
    key,
  ]
    .filter(Boolean)
    .join("+");
}

function keyOf({ key, code }: KeyPress): string | undefined {
  if (/^[a-z]$/i.test(key)) return key.toUpperCase();
  if (/^F([1-9]|1\d|2[0-4])$/.test(key)) return key;
  // Alt may turn the letter into a symbol, and other alphabets have no Latin one.
  const position = /^(?:Key([A-Z])|Digit(\d))$/.exec(code);
  return position?.[1] ?? position?.[2] ?? namedKeys[code];
}
