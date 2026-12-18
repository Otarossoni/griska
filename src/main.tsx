import { invoke, isTauri } from "@tauri-apps/api/core";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { syncLanguage } from "./i18n/i18n";
import { syncClock } from "./lib/clock";
import { applyTheme, storedTheme } from "./lib/theme";
import type { Settings } from "./lib/use-settings";
import { loadRegion } from "./lib/week";
import "./styles/global.css";

applyTheme(storedTheme());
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

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
