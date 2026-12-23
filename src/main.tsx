import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { Pill } from "./features/pill/Pill";
import { syncLanguage } from "./i18n/i18n";
import { syncClock } from "./lib/clock";
import { blockNativeMenu } from "./lib/context-menu";
import { applyTheme, storedTheme } from "./lib/theme";
import type { Settings } from "./lib/use-settings";
import { loadRegion } from "./lib/week";
import { animateWindowLeaving } from "./lib/window-leaving";
import "./styles/global.css";

applyTheme(storedTheme());
blockNativeMenu();
void loadRegion();
// The saved settings win over the copy, which a reinstall can lose.
if (isTauri()) {
  void invoke<Settings>("get_settings").then(({ theme, language, clock }) => {
    applyTheme(theme);
    void syncClock(clock);
    void syncLanguage(language);
  });
}

const root = document.getElementById("root");
if (!root) throw new Error("Root element not found");

/** Both windows load this page. */
const isPill = isTauri() && getCurrentWindow().label === "pill";
if (isTauri() && !isPill) animateWindowLeaving();

createRoot(root).render(
  <StrictMode>
    {isPill ? <Pill /> : <App />}
  </StrictMode>,
);
