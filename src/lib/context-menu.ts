/** Fields that hold text. A slider is an `input` too. */
const TEXT_FIELD = "textarea, input:not([type=range], [type=checkbox], [type=radio])";

export type TextField = HTMLInputElement | HTMLTextAreaElement;

/** What the right button was pressed on. */
export type TextTarget = {
  /** What there is to copy. Empty in a password. */
  text: string;
  /** Where the user can write. */
  field?: TextField;
};

/** `undefined` where there is nothing to do with a text. */
export function textTargetOf(target: EventTarget | null): TextTarget | undefined {
  if (!(target instanceof Element)) return undefined;
  const field = target.closest<TextField>(TEXT_FIELD);
  if (field) {
    if (field.disabled) return undefined;
    const text = field.value.slice(field.selectionStart ?? 0, field.selectionEnd ?? 0);
    return { text: field.type === "password" ? "" : text, field };
  }
  const selection = window.getSelection();
  if (!selection || selection.isCollapsed) return undefined;
  if (!selection.getRangeAt(0).intersectsNode(target)) return undefined;
  const text = selection.toString();
  return text ? { text } : undefined;
}

/**
 * The menu of the web view has items that make no sense in an app, such as "Reload" and, in
 * development, the console. `TextMenu` takes its place.
 */
export function blockNativeMenu(): void {
  document.addEventListener("contextmenu", (event) => event.preventDefault());
}
