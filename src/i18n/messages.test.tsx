import { render, screen } from "@testing-library/react";
import * as fc from "fast-check";
import { expect, it } from "vitest";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import {
  createTranslator,
  formatClockTime,
  formatFullTime,
  formatRelativeTime,
  formatRowTime,
  formatUpdate,
  I18nProvider,
  languages,
  type MessageKey,
  type Translator,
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

it("every join message holds {first} and {next} once", () => {
  for (const [tag, catalog] of catalogs) {
    for (const key of ["row.approvers", "status.join", "status.check_names"]) {
      const message = catalog[key];
      const forms = typeof message === "string" ? [message] : Object.values(message);
      for (const form of forms) {
        for (const slot of ["{first}", "{next}"]) {
          expect(form.split(slot), `${tag}: ${key} ${slot}`).toHaveLength(2);
        }
      }
    }
  }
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

it("substitutes supplied placeholders once and preserves the rest", async () => {
  for (const [tag, catalog] of catalogs) {
    const translate = createTranslator(tag);
    for (const [key, message] of Object.entries(catalog)) {
      if (typeof message !== "string") continue;
      const parts = message.split(/(\{\w+\})/);
      const slots = parts.filter((_, i) => i % 2 === 1);
      const names = slots.map((slot) => slot.slice(1, -1));
      const value = fc.oneof(fc.string(), fc.constantFrom("{count}", "$&", "$1", "$$", ...slots));
      const parameters = fc
        .subarray([...new Set(names)])
        .chain((keys) => fc.record(Object.fromEntries(keys.map((name) => [name, value]))));
      await fc.assert(
        fc.property(parameters, (params) => {
          const expected = parts
            .map((part, i) => (i % 2 === 0 ? part : (params[part.slice(1, -1)] ?? part)))
            .join("");
          expect(translate(key as MessageKey, params), `${tag}: ${key}`).toBe(expected);
        }),
        { numRuns: names.length ? 100 : 1 },
      );
    }
  }
});

const counts = fc.integer({ min: 0, max: 1_000_000 });

it("selects the plural form for the count", async () => {
  for (const [tag, catalog] of catalogs) {
    const translate = createTranslator(tag);
    const rules = new Intl.PluralRules(tag);
    for (const [key, message] of Object.entries(catalog)) {
      if (typeof message === "string") continue;
      await fc.assert(
        fc.property(counts, (count) => {
          const form = message[rules.select(count)] ?? message.other;
          const expected = form.split("{count}").join(String(count));
          expect(translate(key as MessageKey, { count }), `${tag}: ${key}`).toBe(expected);
        }),
        { examples: [[0], [1], [2]] },
      );
    }
  }
});

const t = createTranslator("en");
it("uses the other form for a string count", () => {
  expect(t("tray.tooltip", { count: "1" })).toBe("1 need you");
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

const record: Translator = (key, params) => `${key}:${params?.count ?? params?.time ?? ""}`;
const nowMs = fc.integer({ min: 0, max: 4_000_000_000_000 });
const elapsedMs = fc.oneof(
  fc.integer({ min: -1_000_000_000, max: 59_999 }),
  fc.integer({ min: 60_000, max: 3_599_999 }),
  fc.integer({ min: 3_600_000, max: 86_399_999 }),
  fc.integer({ min: 86_400_000, max: 100_000_000_000 }),
  fc
    .constantFrom(60_000, 3_600_000, 86_400_000)
    .chain((boundary) => fc.integer({ min: boundary - 1, max: boundary + 1 })),
);

const recentMs = fc.integer({ min: 0, max: 59_999 });
const languageTag = fc.constantFrom(...languages.map(({ tag }) => tag));

it("an update under one minute old reads as just now, and an older one carries the relative time", () => {
  return fc.assert(
    fc.property(nowMs, fc.oneof(recentMs, elapsedMs), (now, elapsed) => {
      const time = now - elapsed;
      const expected =
        elapsed < 60_000
          ? record("panel.updated_now")
          : record("panel.updated", { time: formatRelativeTime(time, now, record) });
      expect(formatUpdate(time, now, record)).toBe(expected);
    }),
  );
});

it("with a failure locale the update line carries the clock time", () => {
  return fc.assert(
    fc.property(nowMs, fc.oneof(recentMs, elapsedMs), languageTag, (now, elapsed, tag) => {
      const time = now - elapsed;
      expect(formatUpdate(time, now, record, tag)).toBe(
        record("panel.last_updated", { time: formatClockTime(time, tag) }),
      );
    }),
  );
});

it("the clock time is two digits, a colon and two digits in every shipped language", () => {
  return fc.assert(
    fc.property(languageTag, fc.integer({ min: 0, max: 4_102_444_800_000 }), (tag, time) => {
      expect(formatClockTime(time, tag)).toMatch(/^\d{2}:\d{2}$/);
    }),
  );
});

const units = new Map([
  ["time.minute", 60_000],
  ["time.hour", 3_600_000],
  ["time.day", 86_400_000],
]);

it("reports whole units of elapsed time, starting at one minute", async () => {
  await fc.assert(
    fc.property(nowMs, elapsedMs, (now, elapsed) => {
      const result = formatRelativeTime(now - elapsed, now, record);
      if (elapsed < 60_000) {
        expect(result).toBe("time.now:");
        return;
      }
      const [key, rawCount] = result.split(":");
      const unit = units.get(key);
      if (!unit) throw new Error(`Unexpected unit in ${result}`);
      const count = Number(rawCount);
      expect(Number.isInteger(count)).toBe(true);
      expect(count).toBeGreaterThanOrEqual(1);
      if (key === "time.minute") expect(count).toBeLessThan(60);
      if (key === "time.hour") expect(count).toBeLessThan(24);
      expect(count * unit).toBeLessThanOrEqual(elapsed);
      expect((count + 1) * unit).toBeGreaterThan(elapsed);
    }),
  );
});

it("keeps relative times in order as elapsed time increases", async () => {
  const ranks = ["time.now", ...units.keys()];
  function pair(now: number, elapsed: number) {
    const [key, count] = formatRelativeTime(now - elapsed, now, record).split(":");
    return [ranks.indexOf(key), Number(count)];
  }
  await fc.assert(
    fc.property(nowMs, elapsedMs, elapsedMs, (now, a, b) => {
      const [rankA, countA] = pair(now, Math.min(a, b));
      const [rankB, countB] = pair(now, Math.max(a, b));
      if (rankA === rankB) expect(countA).toBeLessThanOrEqual(countB);
      else expect(rankA).toBeLessThan(rankB);
    }),
  );
});

it.each([
  [59_999, "now"],
  [60_000, "1m ago"],
  [3_599_999, "59m ago"],
  [3_600_000, "1h ago"],
  [86_399_999, "23h ago"],
  [86_400_000, "1d ago"],
] as const)("formats %i milliseconds", (elapsed, expected) => {
  const now = 1_700_000_000_000;
  expect(formatRelativeTime(now - elapsed, now, t)).toBe(expected);
});

const rowNow = Date.parse("2027-01-01T12:00:00Z");
const minute = 60_000;
const hour = 60 * minute;
const day = 24 * hour;

it.each([
  ["en", -minute, "now"],
  ["en", 30_000, "now"],
  ["en", 5 * minute, "5m"],
  ["en", 59 * minute + 59_000, "59m"],
  ["en", 60 * minute, "1h"],
  ["en", 23 * hour + 59 * minute, "23h"],
  ["en", day, "Dec 31"],
  ["en", 179 * day, "Jul 6"],
  ["en", 180 * day, "Jul 2026"],
  ["ja", 5 * minute, "5分"],
  ["ja", 2 * hour, "2時間"],
  ["ja", day, "12月31日"],
  ["ja", 180 * day, "2026年7月"],
] as const)("formats the row time in %s after %i ms as %s", (tag, age, expected) => {
  expect(formatRowTime(rowNow - age, rowNow, createTranslator(tag), tag, "UTC")).toBe(expected);
});

it("shows the row date in the requested time zone", () => {
  const then = Date.parse("2026-12-31T23:30:00Z");
  const now = Date.parse("2027-01-02T00:00:00Z");
  expect(formatRowTime(then, now, t, "en", "Asia/Tokyo")).toBe("Jan 1");
});

it("shows midnight as 00:00 in the full time", () => {
  expect(formatFullTime(Date.parse("2027-01-01T00:00:00Z"), "en", "UTC")).toBe(
    "Jan 1, 2027, 00:00",
  );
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

it("counts additional people in the row language", () => {
  const en = createTranslator("en");
  expect(en("row.more_people", { name: "mika", count: 1 })).toBe("mika +1");
  expect(en("row.more_people", { name: "mika", count: 2 })).toBe("mika +2");
  expect(createTranslator("ja")("row.more_people", { name: "mika", count: 1 })).toBe(
    "mika ほか1人",
  );
});
