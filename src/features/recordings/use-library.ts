import { useState } from "react";
import type { Recording } from "@/lib/recording";
import { matchesFilters, NO_FILTERS, type FilterGroup } from "./library-filters";

export const sortLabels = {
  date: "Data",
  name: "Nome",
  duration: "Duração",
};

export type LibrarySort = keyof typeof sortLabels;
export type LibraryView = "grid" | "list";

const comparators: Record<LibrarySort, (a: Recording, b: Recording) => number> = {
  date: (a, b) => Date.parse(b.recordedAt) - Date.parse(a.recordedAt),
  name: (a, b) => a.title.localeCompare(b.title, "pt-BR"),
  duration: (a, b) => b.durationSeconds - a.durationSeconds,
};

/** Ignores case and accents, so that "reuniao" finds "Reunião". */
const normalize = (text: string) =>
  text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();

/** Search, filter, sort and view of the library. Kept while navigating between screens. */
export function useLibrary(recordings: Recording[]) {
  const [query, setQuery] = useState("");
  const [filters, setFilters] = useState(NO_FILTERS);
  const [sort, setSort] = useState<LibrarySort>("date");
  const [view, setView] = useState<LibraryView>("grid");

  const term = normalize(query.trim());
  const found = recordings.filter(({ title }) => normalize(title).includes(term));
  const items = found
    .filter((recording) => matchesFilters(recording, filters))
    .sort(comparators[sort]);

  return {
    items,
    totalCount: recordings.length,
    query,
    setQuery,
    filters,
    setFilters,
    /** How many recordings an option gives, with the search and the other groups applied. */
    countMatches: (group: FilterGroup, option: FilterGroup["options"][number]) =>
      found.filter(
        (recording) => option.matches(recording) && matchesFilters(recording, filters, group),
      ).length,
    sort,
    setSort,
    view,
    setView,
    reset: () => {
      setQuery("");
      setFilters(NO_FILTERS);
    },
  };
}

export type Library = ReturnType<typeof useLibrary>;
