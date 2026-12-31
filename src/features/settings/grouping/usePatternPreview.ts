import { useEffect, useState } from "react";
import type { PatternPreviewDto } from "@/ipc/generated/PatternPreviewDto";
import type { SettingsStateDto } from "@/ipc/generated/SettingsStateDto";
import { usePatternList } from "./PatternsProvider";
import type { Pattern } from "./patternRows";

type Preview = { id: number; source: string; value: PatternPreviewDto };

export function usePatternPreview(
  selected: Pattern | undefined,
  state: SettingsStateDto,
): {
  preview: Preview | undefined;
  result: PatternPreviewDto | undefined;
  clearResult: () => void;
} {
  const { preview: requestPreview } = usePatternList();
  const [preview, setPreview] = useState<Preview>();
  const [result, setResult] = useState<PatternPreviewDto>();
  const id = selected?.id;
  const source = selected?.source;

  // biome-ignore lint/correctness/useExhaustiveDependencies: Each settings push can change the preview.
  useEffect(() => {
    if (id === undefined || source === undefined) return;
    let visible = true;
    void requestPreview(id, source).then((value) => {
      if (!visible || !value) return;
      setPreview({ id, source, value });
      if (value.outcome.kind !== "rejected") setResult(value);
    });
    return () => {
      visible = false;
    };
  }, [id, source, requestPreview, state]);

  return {
    preview: preview?.id === id ? preview : undefined,
    result,
    clearResult: () => setResult(undefined),
  };
}
