import { useEffect, useState } from "react";
import type { PatternPreviewDto } from "@/ipc/generated/PatternPreviewDto";
import type { SettingsStateDto } from "@/ipc/generated/SettingsStateDto";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "@/ipc/send";

type Target = { id: number; source: string };
type Preview = Target & { value: PatternPreviewDto };

export function usePatternPreview(
  target: Target | undefined,
  state: SettingsStateDto,
): {
  preview: Preview | undefined;
  result: PatternPreviewDto | undefined;
  clearResult: () => void;
} {
  const client = useIpc();
  const [preview, setPreview] = useState<Preview>();
  const [result, setResult] = useState<PatternPreviewDto>();
  const id = target?.id;
  const source = target?.source;

  // biome-ignore lint/correctness/useExhaustiveDependencies: Each settings push can change the preview.
  useEffect(() => {
    if (id === undefined || source === undefined) return;
    let visible = true;
    send(
      client.previewPattern(source).then((value) => {
        if (!visible) return;
        setPreview({ id, source, value });
        if (value.outcome.kind !== "rejected") setResult(value);
      }),
    );
    return () => {
      visible = false;
    };
  }, [id, source, client, state]);

  return {
    preview: preview?.id === id ? preview : undefined,
    result,
    clearResult: () => setResult(undefined),
  };
}
