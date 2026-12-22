/** Mirrors `Provider` in src-tauri/src/summary/mod.rs. */
export type Provider = "openai";

export const providerNames: Record<Provider, string> = { openai: "OpenAI" };

/** Mirrors `ProviderModel` in src-tauri/src/summary/mod.rs. */
export type ProviderModel = {
  id: string;
  /** `YYYY-MM-DD`, once it is announced. */
  shutdownDate: string | null;
};
