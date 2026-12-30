import { render, screen } from "@testing-library/react";
import { expect, it } from "vitest";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import {
  createTranslator,
  formatRelativeTime,
  I18nProvider,
  languages,
  type MessageKey,
  useT,
} from ".";
import { type Catalog, catalogs } from "./messages";

type RawCatalog = Record<string, string | Record<string, string>>;

function signature(catalog: RawCatalog) {
  return Object.entries(catalog)
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([key, message]) => {
      expect(key).toMatch(
        /^(panel|row|action|status|banner|login|settings|tray|notification|time|pattern)(\.[a-z]+(_[a-z]+)*)+$/,
      );
      for (const { index } of key.matchAll(/\./g)) {
        expect(Object.hasOwn(catalog, key.slice(0, index)), key).toBe(false);
      }
      const forms = typeof message === "string" ? { other: message } : message;
      expect(typeof forms.other, key).toBe("string");
      const slots = new Set(Object.values(forms).flatMap((form) => form.match(/\{\w+\}/g) ?? []));
      for (const [category, form] of Object.entries(forms)) {
        for (const tail of form.split("{").slice(1)) {
          expect(tail, `${key}.${category}`).toContain("}");
        }
        for (const slot of slots) {
          if (category !== "other" && slot === "{count}") continue;
          expect(form, `${key}.${category}`).toContain(slot);
        }
      }
      return [key, [...slots].sort()];
    });
}

function checkCatalog(catalog: RawCatalog, reference: RawCatalog) {
  expect(signature(catalog)).toEqual(signature(reference));
}

it("ships every English key and placeholder in tag order", () => {
  const tags = languages.map(({ tag }) => tag);
  expect([...catalogs.keys()]).toEqual([...tags].sort());
  for (const catalog of catalogs.values()) checkCatalog(catalog, en);
});

function checkCategories(tag: string, catalog: RawCatalog) {
  const categories = new Intl.PluralRules(tag).resolvedOptions().pluralCategories.sort();
  for (const [key, message] of Object.entries(catalog)) {
    if (typeof message === "string") continue;
    expect(Object.keys(message).sort(), `${tag}: ${key}`).toEqual(categories);
  }
}

it("requires exactly the plural categories of each language", () => {
  for (const [tag, catalog] of catalogs) checkCategories(tag, catalog);
  expect(() => checkCategories("en", { "time.test": { oen: "a", other: "b" } })).toThrow();
  expect(() => checkCategories("en", { "time.test": { other: "b" } })).toThrow();
});

it("requires matching keys and slots and allows only {count} to be omitted outside other", () => {
  const reference = { "time.test": { one: "{name}", other: "{name} {count}" } };
  checkCatalog({ "time.test": "{name} {count}" }, reference);
  expect(() => checkCatalog({ "time.missing": "{name} {count}" }, reference)).toThrow();
  expect(() => checkCatalog({ "time.test": { one: "{name} {count}" } }, reference)).toThrow();
  expect(() => checkCatalog({ "time.test": "{count}" }, reference)).toThrow();
  for (const forms of [
    { one: "{name} {count}", other: "{name}" },
    { one: "{name}", other: "{count}" },
    { one: "{count}", other: "{name} {count}" },
  ]) {
    expect(() => checkCatalog({ "time.test": forms }, reference)).toThrow();
  }
});

it("rejects a placeholder that is never closed", () => {
  for (const message of ["{name", "{a{b}", { one: "{name}", other: "{name" }]) {
    const catalog = { "time.test": message };
    expect(() => checkCatalog(catalog, catalog)).toThrow("time.test.other");
  }
});

it("rejects a key that is also a prefix of another key", () => {
  const catalog = { "time.test": "a", "time.test.more.detail": "b" };
  expect(() => checkCatalog(catalog, catalog)).toThrow();
});

const t = createTranslator("en");
it("uses a numeric count only and preserves missing arguments", () => {
  expect(t("tray.tooltip", { count: 1 })).toBe("1 needs you");
  expect(t("tray.tooltip", { count: 2 })).toBe("2 need you");
  expect(t("tray.tooltip", { count: "1" })).toBe("1 need you");
  expect(t("tray.tooltip")).toBe(en["tray.tooltip"].other);
  expect(t("settings.grouping.hint")).toBe(en["settings.grouping.hint"]);
  expect(t("notification.comments", { title: "{count}", count: 1 })).toBe("{count} · 1 comment");
  expect(createTranslator("ja")("tray.tooltip", { count: 1 })).toBe(
    ja["tray.tooltip"].other.replace("{count}", "1"),
  );
});

it("falls back by tag and by key, including English plural rules", () => {
  expect(createTranslator("unknown tag")("tray.tooltip", { count: 1 })).toBe("1 needs you");
  expect(t("panel.missing" as MessageKey)).toBe("panel.missing");
  const partial: Catalog = { ...ja };
  delete partial["tray.tooltip"];
  const original = catalogs.get("ja");
  catalogs.set("ja", partial);
  try {
    expect(createTranslator("ja")("tray.tooltip", { count: 1 })).toBe("1 needs you");
  } finally {
    catalogs.set("ja", original as Catalog);
  }
});

it.each([
  [-1, "now"],
  [0, "now"],
  [59_999, "now"],
  [60_000, "1m ago"],
  [3_599_999, "59m ago"],
  [3_600_000, "1h ago"],
  [86_399_999, "23h ago"],
  [86_400_000, "1d ago"],
  [180_000_000, "2d ago"],
] as const)("formats %i milliseconds", (elapsed, expected) => {
  const now = 1_700_000_000_000;
  expect(formatRelativeTime(now - elapsed, now, t)).toBe(expected);
});

function Label() {
  const translate = useT();
  return <span>{translate("panel.refresh")}</span>;
}

it("updates consumers when the language changes", () => {
  const { rerender } = render(
    <I18nProvider tag="en">
      <Label />
    </I18nProvider>,
  );
  expect(screen.getByText(en["panel.refresh"])).toBeDefined();
  rerender(
    <I18nProvider tag="ja">
      <Label />
    </I18nProvider>,
  );
  expect(screen.getByText(ja["panel.refresh"])).toBeDefined();
});
