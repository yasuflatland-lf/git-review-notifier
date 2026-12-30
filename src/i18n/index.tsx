import { createContext, type ReactNode, useContext, useEffect, useMemo } from "react";
import { createTranslator } from "./messages";

export {
  createTranslator,
  formatClockTime,
  formatRelativeTime,
  formatUpdate,
  languages,
  type MessageKey,
  type Translator,
} from "./messages";

const TranslationContext = createContext(createTranslator("en"));

export function I18nProvider({ tag, children }: { tag: string; children: ReactNode }) {
  const translate = useMemo(() => createTranslator(tag), [tag]);
  useEffect(() => {
    document.documentElement.lang = tag;
  }, [tag]);
  return <TranslationContext.Provider value={translate}>{children}</TranslationContext.Provider>;
}

export function useT() {
  return useContext(TranslationContext);
}
