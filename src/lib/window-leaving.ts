import { listen } from "@tauri-apps/api/event";

/** The same as `LEAVING_TIME` in `tray.rs`, which hides the window afterwards. */
const DURATION_MS = 130;
const ENTERING_MS = 180;

/**
 * Shrinks and fades the window before it goes to the tray. The desktop cannot do it: its animation
 * leaves an outline around the transparent corners.
 */
export function animateWindowLeaving() {
  let animation: Animation | undefined;
  void listen<boolean>("window-leaving", ({ payload: isLeaving }) => {
    if (!isLeaving) {
      animation?.cancel();
      animation = undefined;
      return;
    }
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    animation ??= document.body.animate(
      { opacity: [1, 0], transform: ["none", "scale(0.925)"] },
      { duration: DURATION_MS, easing: "ease-in", fill: "forwards" },
    );
  });
  // The window came back with something else in it, as at the end of the onboarding.
  void listen("window-entering", () => {
    if (!animation) return;
    animation.cancel();
    animation = undefined;
    document.body.animate({ opacity: [0, 1] }, { duration: ENTERING_MS, easing: "ease-out" });
  });
}
