import { invoke, isTauri } from "@tauri-apps/api/core";
import type { Language } from "@/i18n/languages";

/** Days as in `Date.getDay`. */
const SUNDAY = 0;
const MONDAY = 1;
const FRIDAY = 5;
const SATURDAY = 6;

/**
 * Countries whose week does not start on Monday, from the Unicode CLDR. `Intl.Locale` has them
 * too, but not in every web view.
 */
const SUNDAY_REGIONS = new Set(
  (
    "AG AS BD BR BS BT BW BZ CA CO DM DO ET GT GU HK HN ID IL IN JM JP KE KH KR LA MH MM MO MT " +
    "MX MZ NI NP PA PE PH PK PR PT PY SA SG SV TH TT TW UM US VE VI WS YE ZA ZW"
  ).split(" "),
);
const SATURDAY_REGIONS = new Set("AF BH DJ DZ EG IQ IR JO KW LY OM QA SD SY".split(" "));

/** Without a country, the language decides: Brazil and the United States start on Sunday. */
export function firstWeekdayOf(region: string | undefined, language: Language): number {
  if (!region) return language === "pt-BR" || language === "en" ? SUNDAY : MONDAY;
  if (SUNDAY_REGIONS.has(region)) return SUNDAY;
  if (SATURDAY_REGIONS.has(region)) return SATURDAY;
  return region === "MV" ? FRIDAY : MONDAY;
}

let systemRegion: string | undefined;

/** Read once, when the app opens: the country does not follow the language of the interface. */
export async function loadRegion(): Promise<void> {
  if (isTauri()) systemRegion = (await invoke<string | null>("get_region")) ?? undefined;
  else systemRegion = new Intl.Locale(navigator.language).region;
}

/** The day that starts the week where the user is, 0 for Sunday. */
export function getFirstWeekday(language: Language): number {
  return firstWeekdayOf(systemRegion, language);
}
