import { getMessages } from "@/i18n/i18n";
import type { Messages } from "@/i18n/locales/pt-BR";
import { toDay } from "@/lib/day";
import { daysSince } from "@/lib/format-recorded-at";
import type { Recording } from "@/lib/recording";
import { formatDayRange, formatDurationRange, isInRange, type Range } from "./filter-ranges";

const MINUTE = 60;

export type Filters = {
  /** Ids of the chosen options. */
  options: string[];
  /** Custom ranges. Undefined when not in use. */
  days?: Range<string>;
  seconds?: Range<number>;
};

export const NO_FILTERS: Filters = { options: [] };

/** Text of a group or of an option, in the language in use. */
export const filterLabel = {
  group: (group: FilterGroup) => getMessages().recordings.filters.groups[group.id],
  option: (option: FilterOption) => getMessages().recordings.filters.options[option.id],
};

type FilterTexts = Messages["recordings"]["filters"];

type FilterOption = {
  /** Also the key of its text, in `options` of the filters in the catalogs. */
  id: keyof FilterTexts["options"];
  matches: (recording: Recording) => boolean;
};

export type FilterGroup = {
  /** Also the key of its text, in `groups` of the filters in the catalogs. */
  id: keyof FilterTexts["groups"];
  /** Whether choosing an option replaces the previous one. */
  isExclusive?: boolean;
  /** Range that can be used in place of the options. */
  custom?: "days" | "seconds";
  options: FilterOption[];
};

/** Option ids are unique across groups. */
export const filterGroups: FilterGroup[] = [
  {
    id: "period",
    isExclusive: true,
    custom: "days",
    options: [
      { id: "today", matches: (r) => daysSince(r.recordedAt) < 1 },
      { id: "week", matches: (r) => daysSince(r.recordedAt) < 7 },
      { id: "month", matches: (r) => daysSince(r.recordedAt) < 30 },
    ],
  },
  {
    id: "duration",
    custom: "seconds",
    options: [
      { id: "up-to-1", matches: (r) => r.durationSeconds <= MINUTE },
      {
        id: "1-to-15",
        matches: (r) => r.durationSeconds > MINUTE && r.durationSeconds <= 15 * MINUTE,
      },
      {
        id: "15-to-45",
        matches: (r) => r.durationSeconds > 15 * MINUTE && r.durationSeconds <= 45 * MINUTE,
      },
      { id: "over-45", matches: (r) => r.durationSeconds > 45 * MINUTE },
    ],
  },
  {
    id: "transcription",
    options: [
      { id: "not-transcribed", matches: (r) => r.transcription === "none" },
      { id: "queued", matches: (r) => r.transcription === "pending" },
      { id: "transcribed", matches: (r) => r.transcription === "done" },
    ],
  },
];

/** Whether a recording is in the custom range of a group. Undefined when it is not in use. */
function matchesCustom(recording: Recording, group: FilterGroup, { days, seconds }: Filters) {
  if (group.custom === "days" && days) {
    return isInRange(toDay(new Date(recording.recordedAt)), days);
  }
  if (group.custom === "seconds" && seconds) {
    // As shown in the list, where 34.6 seconds are 0:34.
    return isInRange(Math.floor(recording.durationSeconds), seconds);
  }
  return undefined;
}

/** Any choice within a group, and every group. Groups without a choice let all pass. */
export function matchesFilters(recording: Recording, filters: Filters, ignored?: FilterGroup) {
  return filterGroups.every((group) => {
    if (group === ignored) return true;
    const custom = matchesCustom(recording, group, filters);
    if (custom !== undefined) return custom;
    const chosen = group.options.filter(({ id }) => filters.options.includes(id));
    return chosen.length === 0 || chosen.some(({ matches }) => matches(recording));
  });
}

const withoutOptionsOf = (group: FilterGroup, options: string[]) =>
  options.filter((id) => !group.options.some((option) => option.id === id));

/** Choosing an option turns off the custom range of its group. */
export function toggleOption(filters: Filters, group: FilterGroup, id: string): Filters {
  const { options } = filters;
  if (options.includes(id)) return { ...filters, options: options.filter((other) => other !== id) };
  const kept = group.isExclusive ? withoutOptionsOf(group, options) : options;
  const next = { ...filters, options: [...kept, id] };
  return group.custom ? { ...next, [group.custom]: undefined } : next;
}

/** Turning on the custom range of a group turns off its options. It starts without limits. */
export function toggleCustom(filters: Filters, group: FilterGroup): Filters {
  if (!group.custom) return filters;
  if (filters[group.custom]) return { ...filters, [group.custom]: undefined };
  return { ...filters, options: withoutOptionsOf(group, filters.options), [group.custom]: {} };
}

type ActiveFilter = { key: string; label: string; remove: (filters: Filters) => Filters };

/** What narrows the list now, in the order of the groups. */
export function listActiveFilters(filters: Filters): ActiveFilter[] {
  return filterGroups.flatMap((group) => {
    const active: ActiveFilter[] = group.options
      .filter(({ id }) => filters.options.includes(id))
      .map((option) => ({
        key: option.id,
        label: filterLabel.option(option),
        remove: (current) => toggleOption(current, group, option.id),
      }));
    const label =
      group.custom === "days"
        ? filters.days && formatDayRange(filters.days)
        : group.custom === "seconds"
          ? filters.seconds && formatDurationRange(filters.seconds)
          : undefined;
    if (group.custom && label) {
      active.push({ key: group.custom, label, remove: (current) => toggleCustom(current, group) });
    }
    return active;
  });
}
