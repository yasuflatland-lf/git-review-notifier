import { createContext, type ReactNode, useContext, useEffect, useMemo } from "react";
import { createTranslator } from "./messages";

export {
  createTranslator,
  formatClockTime,
  formatFullTime,
  formatRelativeTime,
  formatRowTime,
  formatUpdate,
  languages,
  type MessageKey,
  type Translator,
} from "./messages";

const TranslationContext = createContext({ tag: "en", translate: createTranslator("en") });

export function I18nProvider({ tag, children }: { tag: string; children: ReactNode }) {
  const value = useMemo(() => ({ tag, translate: createTranslator(tag) }), [tag]);
  useEffect(() => {
    document.documentElement.lang = tag;
  }, [tag]);
  return <TranslationContext.Provider value={value}>{children}</TranslationContext.Provider>;
}

export function useT() {
  return useContext(TranslationContext).translate;
}

export function useLocale(): string {
  return useContext(TranslationContext).tag;
}
