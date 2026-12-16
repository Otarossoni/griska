import { useState } from "react";
import type { Recording } from "@/data/recordings";

const WEEK_MS = 7 * 24 * 60 * 60 * 1000;
const LONG_RECORDING_SECONDS = 45 * 60;

export const filterLabels = {
  all: "Todas",
  week: "Esta semana",
  split: "Faixas separadas",
  long: "Mais de 45 min",
};

export const sortLabels = {
  date: "Data",
  name: "Nome",
  duration: "Duração",
};

export type LibraryFilter = keyof typeof filterLabels;
export type LibrarySort = keyof typeof sortLabels;
export type LibraryView = "grid" | "list";

const filters: Record<LibraryFilter, (recording: Recording) => boolean> = {
  all: () => true,
  week: ({ recordedAt }) => Date.now() - Date.parse(recordedAt) <= WEEK_MS,
  split: ({ hasSplitTracks }) => hasSplitTracks,
  long: ({ durationSeconds }) => durationSeconds > LONG_RECORDING_SECONDS,
};

const comparators: Record<LibrarySort, (a: Recording, b: Recording) => number> = {
  date: (a, b) => Date.parse(b.recordedAt) - Date.parse(a.recordedAt),
  name: (a, b) => a.name.localeCompare(b.name, "pt-BR"),
  duration: (a, b) => b.durationSeconds - a.durationSeconds,
};

/** Ignores case and accents, so that "reuniao" finds "Reunião". */
const normalize = (text: string) =>
  text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();

/** Search, filter, sort and view of the library. Kept while navigating between screens. */
export function useLibrary(recordings: Recording[]) {
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<LibraryFilter>("all");
  const [sort, setSort] = useState<LibrarySort>("date");
  const [view, setView] = useState<LibraryView>("grid");

  const term = normalize(query.trim());
  const items = recordings
    .filter((recording) => filters[filter](recording) && normalize(recording.name).includes(term))
    .sort(comparators[sort]);

  return {
    items,
    totalCount: recordings.length,
    totalBytes: recordings.reduce((total, { sizeBytes }) => total + sizeBytes, 0),
    query,
    setQuery,
    filter,
    setFilter,
    sort,
    setSort,
    view,
    setView,
    reset: () => {
      setQuery("");
      setFilter("all");
    },
  };
}

export type Library = ReturnType<typeof useLibrary>;
