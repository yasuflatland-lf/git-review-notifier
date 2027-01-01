import type english from "../../locales/en.json";
import languages from "../../locales/index.json";

export { languages };
export type MessageKey = keyof typeof english;
export type Translator = (key: MessageKey, params?: Record<string, string | number>) => string;
type Forms = Partial<Record<Intl.LDMLPluralRule, string>> & { other: string };
export type Catalog = Record<string, string | Forms>;

const files = import.meta.glob<Catalog>(["../../locales/*.json", "!../../locales/index.json"], {
  eager: true,
  import: "default",
});

export const catalogs = new Map(
  languages.map(({ tag }) => [tag, files[`../../locales/${tag}.json`]]),
);

export function createTranslator(tag: string): Translator {
  const sources = [tag, "en"].flatMap((source) => {
    const catalog = catalogs.get(source);
    return catalog ? [{ catalog, rules: new Intl.PluralRules(source) }] : [];
  });
  return (key, params = {}) => {
    const source = sources.find(({ catalog }) => Object.hasOwn(catalog, key));
    if (!source) return key;

    const message = source.catalog[key];
    let template: string;
    if (typeof message === "string") {
      template = message;
    } else {
      const category =
        typeof params.count === "number" ? source.rules.select(params.count) : "other";
      template = message[category] ?? message.other;
    }
    return template.replace(/\{(\w+)\}/g, (slot, name) =>
      Object.hasOwn(params, name) ? String(params[name]) : slot,
    );
  };
}

export function formatRelativeTime(then: number, now: number, t: Translator): string {
  const minutes = Math.floor((now - then) / 60_000);
  if (minutes < 1) return t("time.now");
  if (minutes < 60) return t("time.minute", { count: minutes });
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return t("time.hour", { count: hours });
  return t("time.day", { count: Math.floor(hours / 24) });
}

export function formatRowTime(
  then: number,
  now: number,
  t: Translator,
  locale: string,
  timeZone?: string,
): string {
  const minutes = Math.floor((now - then) / 60_000);
  if (minutes < 1) return t("time.now");
  if (minutes < 60) return t("time.short_minute", { count: minutes });
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return t("time.short_hour", { count: hours });
  if (hours < 180 * 24) {
    return new Intl.DateTimeFormat(locale, { month: "short", day: "numeric", timeZone }).format(
      then,
    );
  }
  return new Intl.DateTimeFormat(locale, { year: "numeric", month: "short", timeZone }).format(
    then,
  );
}

export function formatFullTime(time: number, locale: string, timeZone?: string): string {
  return new Intl.DateTimeFormat(locale, {
    dateStyle: "medium",
    timeStyle: "short",
    hourCycle: "h23",
    timeZone,
  }).format(time);
}

export function formatClockTime(time: number, locale: string) {
  return new Intl.DateTimeFormat(locale, {
    hourCycle: "h23",
    hour: "2-digit",
    minute: "2-digit",
  }).format(time);
}

export function formatUpdate(time: number, now: number, t: Translator, failureLocale?: string) {
  if (failureLocale) return t("panel.last_updated", { time: formatClockTime(time, failureLocale) });
  return now - time < 60_000
    ? t("panel.updated_now")
    : t("panel.updated", { time: formatRelativeTime(time, now, t) });
}
