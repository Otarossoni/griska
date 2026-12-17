/** Formats how many words a text has, as `1 palavra` or `12 palavras`. */
export function countWords(text: string): string {
  const count = text.split(/\s+/).filter(Boolean).length;
  return count === 1 ? "1 palavra" : `${count} palavras`;
}
