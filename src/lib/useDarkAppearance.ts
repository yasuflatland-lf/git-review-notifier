import { useLayoutEffect } from "react";
import { applyDarkAppearance, type DarkLevels } from "@/tokens/darkAppearance";

export function useDarkAppearance(levels: DarkLevels | undefined) {
  const { background, text } = levels ?? {};
  useLayoutEffect(() => {
    if (background !== undefined && text !== undefined) {
      applyDarkAppearance({ background, text });
    }
  }, [background, text]);
}
