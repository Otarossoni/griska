/** Expanded sidebar width limits, in pixels. */
export const SIDEBAR_WIDTH = { min: 200, default: 220, max: 320 };

export function clampSidebarWidth(width: number): number {
  return Math.round(Math.min(SIDEBAR_WIDTH.max, Math.max(SIDEBAR_WIDTH.min, width)));
}
