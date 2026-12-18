import { act, createElement } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, describe, expect, it } from "vitest";
import { getLanguage, getMessages, setLanguage, useI18n } from "./i18n";

// Lets `act` flush the renders, as a test runner for React would.
Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });

afterEach(() => setLanguage("pt-BR"));

describe("setLanguage", () => {
  it("changes the texts, the page and the copy read at the next start", () => {
    // The test browser starts in English, and nothing would change.
    setLanguage("pt-BR");
    setLanguage("en");

    expect(getLanguage()).toBe("en");
    expect(getMessages().screens.home).toBe("Home");
    expect(document.documentElement.lang).toBe("en");
    expect(localStorage.getItem("griska.language")).toBe("en");
  });

  it("renders the components again", () => {
    setLanguage("pt-BR");
    function Title() {
      return createElement("h1", null, useI18n().t.screens.settings);
    }
    const container = document.createElement("div");
    const root = createRoot(container);

    act(() => root.render(createElement(Title)));
    expect(container.textContent).toBe("Configurações");
    act(() => setLanguage("en"));
    expect(container.textContent).toBe("Settings");

    act(() => root.unmount());
  });
});
