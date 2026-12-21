import { useMemo, useState } from "react";

/** Where the term is, in the original text of a line. */
export type Hit = { line: number; start: number; end: number };

/** Without accents or capitals. NFKD also splits letters such as "ﬁ". */
function simplify(text: string): string {
  // In Cyrillic, й and ё are letters of their own, not и and е with a mark.
  if (/\p{Script=Cyrillic}/u.test(text)) return text.toLowerCase();
  return text.normalize("NFKD").replace(/\p{M}/gu, "").toLowerCase();
}

/** Every place of `term` in `texts`, ignoring accents and capitals. */
export function findHits(texts: string[], term: string): Hit[] {
  const wanted = simplify(term.trim());
  if (!wanted) return [];
  const hits: Hit[] = [];
  texts.forEach((text, line) => {
    // Each character of the line on its own, so that the hits map back to the line.
    let simple = "";
    const origins: number[] = [];
    let index = 0;
    for (const character of text) {
      const part = simplify(character);
      simple += part;
      for (let i = 0; i < part.length; i += 1) origins.push(index);
      index += character.length;
    }
    origins.push(index);
    for (let at = simple.indexOf(wanted); at !== -1; at = simple.indexOf(wanted, at + wanted.length)) {
      const start = origins[at]!;
      const previous = hits.at(-1);
      // A character that becomes several, such as "…", is one hit at most.
      if (previous?.line === line && start < previous.end) continue;
      const last = origins[at + wanted.length - 1]!;
      let end = last + (text.codePointAt(last)! > 0xffff ? 2 : 1);
      // An accent written apart belongs to its letter.
      while (end < text.length && /\p{M}/u.test(text[end]!)) end += 1;
      hits.push({ line, start, end });
    }
  });
  return hits;
}

/** A term to look for in the lines of a transcript, and the hit being shown. */
export function useTranscriptSearch(texts: string[]) {
  const [term, setTermState] = useState("");
  const [current, setCurrent] = useState(0);
  const hits = useMemo(() => findHits(texts, term), [texts, term]);
  const go = (step: number) =>
    setCurrent((current) => (hits.length ? (current + step + hits.length) % hits.length : 0));

  return {
    term,
    setTerm: (next: string) => {
      setTermState(next);
      setCurrent(0);
    },
    hits,
    current: hits.length ? Math.min(current, hits.length - 1) : -1,
    next: () => go(1),
    previous: () => go(-1),
    clear: () => {
      setTermState("");
      setCurrent(0);
    },
  };
}
