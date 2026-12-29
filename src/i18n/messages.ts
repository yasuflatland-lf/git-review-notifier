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
const englishRules = new Intl.PluralRules("en");

export function createTranslator(tag: string): Translator {
  const chosen = catalogs.get(tag);
  const rules = chosen ? new Intl.PluralRules(tag) : englishRules;
  return (key, params = {}) => {
    const local = chosen && Object.hasOwn(chosen, key);
    const catalog = local ? chosen : catalogs.get("en");
    if (!catalog || !Object.hasOwn(catalog, key)) return key;

    const message = catalog[key];
    let template: string;
    if (typeof message === "string") {
      template = message;
    } else {
      const category =
        typeof params.count === "number"
          ? (local ? rules : englishRules).select(params.count)
          : "other";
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
