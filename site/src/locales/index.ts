import en from "./en.json" with { type: "json" };
import ja from "./ja.json" with { type: "json" };

export type Copy = typeof en;
export type Language = "ja" | "en";
export const catalogs = { ja, en } satisfies Record<Language, Copy>;
