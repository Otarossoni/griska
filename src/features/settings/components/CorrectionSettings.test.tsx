import { act, useState } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { setLanguage } from "@/i18n/i18n";
import type { Correction } from "@/lib/use-settings";
import { CorrectionSettings } from "./CorrectionSettings";

let root: Root;

async function mount(initial: Correction[] = []) {
  const onChange = vi.fn();
  function Probe() {
    const [corrections, setCorrections] = useState(initial);
    return (
      <CorrectionSettings
        corrections={corrections}
        onChange={(next) => {
          onChange(next);
          setCorrections(next);
        }}
      />
    );
  }
  const container = document.body.appendChild(document.createElement("div"));
  root = createRoot(container);
  await act(async () => root.render(<Probe />));
  return { onChange, container };
}

const inputs = (container: Element, label: string) =>
  [...container.querySelectorAll<HTMLInputElement>(`input[aria-label="${label}"]`)];

const button = (container: Element, label: string) =>
  [...container.querySelectorAll<HTMLButtonElement>("button")].filter(
    (element) => element.getAttribute("aria-label") === label || element.textContent === label,
  );

const type = (input: HTMLInputElement, value: string) =>
  act(async () => {
    input.focus();
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, value);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });

const leave = (input: HTMLInputElement) => act(async () => input.blur());

const press = (target: Element, key: string) =>
  act(async () => {
    target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
  });

const click = (element: HTMLElement) => act(async () => element.click());

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  setLanguage("pt-BR");
});

afterEach(() => {
  act(() => root.unmount());
  document.body.innerHTML = "";
});

describe("CorrectionSettings", () => {
  it("adds a row", async () => {
    const { container, onChange } = await mount();
    await click(button(container, "Adicionar correção")[0]!);

    const from = inputs(container, "Como sai");
    expect(from).toHaveLength(1);
    expect(from[0]!.value).toBe("");
    expect(document.activeElement).toBe(from[0]);
    expect(onChange).not.toHaveBeenCalled();
  });

  it("saves on leaving the field", async () => {
    const { container, onChange } = await mount();
    await click(button(container, "Adicionar correção")[0]!);
    await type(inputs(container, "Como sai")[0]!, "Grisca");
    await type(inputs(container, "Como deve ficar")[0]!, "Griska");
    await leave(inputs(container, "Como deve ficar")[0]!);

    expect(onChange).toHaveBeenLastCalledWith([{ from: "Grisca", to: "Griska" }]);
  });

  it("saves on Enter", async () => {
    const { container, onChange } = await mount([{ from: "Grisca", to: "Griska" }]);
    const to = inputs(container, "Como deve ficar")[0]!;
    await type(to, "GRISKA");
    await press(to, "Enter");

    expect(onChange).toHaveBeenLastCalledWith([{ from: "Grisca", to: "GRISKA" }]);
  });

  it("removes a row", async () => {
    const { container, onChange } = await mount([
      { from: "Grisca", to: "Griska" },
      { from: "pull request", to: "PR" },
    ]);
    await click(button(container, "Excluir correção")[0]!);

    expect(onChange).toHaveBeenLastCalledWith([{ from: "pull request", to: "PR" }]);
    expect(inputs(container, "Como sai")).toHaveLength(1);
  });

  it("warns about a repeated word on the later rows only", async () => {
    const { container } = await mount([
      { from: "Grisca", to: "A" },
      { from: " grisca ", to: "B" },
    ]);
    const rows = [...container.querySelectorAll("li")];
    const warning = "Já existe uma correção para esta palavra. Vale a primeira.";

    expect(rows[0]!.textContent).not.toContain(warning);
    expect(rows[1]!.textContent).toContain(warning);
  });

  it("keeps partial rows", async () => {
    const { container, onChange } = await mount();
    await click(button(container, "Adicionar correção")[0]!);
    await type(inputs(container, "Como sai")[0]!, "Grisca");
    await leave(inputs(container, "Como sai")[0]!);

    expect(onChange).toHaveBeenLastCalledWith([{ from: "Grisca", to: "" }]);
  });

  it("keeps a new row while moving between its fields", async () => {
    const { container } = await mount();
    await click(button(container, "Adicionar correção")[0]!);
    await act(async () => inputs(container, "Como deve ficar")[0]!.focus());

    expect(inputs(container, "Como sai")).toHaveLength(1);
    expect(document.activeElement).toBe(inputs(container, "Como deve ficar")[0]);
  });

  it("drops an empty row when the focus leaves the list", async () => {
    const { container, onChange } = await mount([{ from: "Grisca", to: "Griska" }]);
    await click(button(container, "Adicionar correção")[0]!);
    await act(async () => button(container, "Adicionar correção")[0]!.focus());

    expect(inputs(container, "Como sai")).toHaveLength(1);
    expect(onChange).not.toHaveBeenCalled();
  });

  it("undoes the edit on Escape", async () => {
    const { container, onChange } = await mount([{ from: "Grisca", to: "Griska" }]);
    const from = inputs(container, "Como sai")[0]!;
    await type(from, "Outro");
    await press(from, "Escape");
    await leave(inputs(container, "Como sai")[0]!);

    expect(inputs(container, "Como sai")[0]!.value).toBe("Grisca");
    expect(onChange).not.toHaveBeenCalled();
  });
});
