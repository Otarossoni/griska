import { invoke, isTauri } from "@tauri-apps/api/core";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { applyTheme, storedTheme } from "./lib/theme";
import type { Settings } from "./lib/use-settings";
import "./styles/global.css";

applyTheme(storedTheme());
// The saved settings win over the copy, which a reinstall can lose.
if (isTauri()) void invoke<Settings>("get_settings").then(({ theme }) => applyTheme(theme));

const root = document.getElementById("root");
if (!root) throw new Error("Root element not found");

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
