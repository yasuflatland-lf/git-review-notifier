import { Moon, Type } from "lucide-react";
import { type JSX, useEffect, useLayoutEffect, useState } from "react";
import { Button } from "@/components/Button";
import { Card } from "@/components/Card";
import { SliderRow } from "@/components/SliderRow";
import { WarningText } from "@/components/WarningText";
import { useT } from "@/i18n";
import type { DarkAppearanceDto } from "@/ipc/generated/DarkAppearanceDto";
import { useIpc } from "@/ipc/IpcProvider";
import { minimumContrast } from "@/tokens/contrast";
import { applyDarkAppearance, lowestContrast } from "@/tokens/darkAppearance";

function equal(a: DarkAppearanceDto, b: DarkAppearanceDto) {
  return a.background === b.background && a.text === b.text;
}

export function DarkAppearanceCard({
  saved,
  initial,
}: {
  saved: DarkAppearanceDto;
  initial: DarkAppearanceDto;
}): JSX.Element {
  const client = useIpc();
  const t = useT();
  const [pending, setPending] = useState<DarkAppearanceDto>();
  const [dragged, setDragged] = useState<DarkAppearanceDto>();
  const shown = dragged ?? pending ?? saved;

  // Only a push can confirm an edit, even when it returns to the starting levels.
  useLayoutEffect(() => {
    setPending((current) => (current && equal(current, saved) ? undefined : current));
    // Leaving General ends the preview even if the command is still in flight.
    return () => applyDarkAppearance(saved);
  }, [saved]);

  // Apply the preview after the parent's layout effect sets the saved colors.
  useEffect(() => {
    applyDarkAppearance(dragged ?? pending ?? saved);
  }, [dragged, pending, saved]);

  function save(next: DarkAppearanceDto) {
    setDragged(undefined);
    setPending(next);
    void client.setDarkAppearance(next).catch((error) => {
      setPending((current) => (current === next ? undefined : current));
      console.error(error);
    });
  }

  return (
    <Card>
      <SliderRow
        name={t("settings.general.dark_background")}
        icon={<Moon />}
        startLabel={t("settings.general.darker")}
        endLabel={t("settings.general.lighter")}
        value={shown.background}
        onChange={(background) => setDragged({ ...shown, background })}
        onDragEnd={() => setDragged(undefined)}
        onCommit={(background) => save({ ...shown, background })}
      />
      <SliderRow
        name={t("settings.general.dark_text")}
        icon={<Type />}
        startLabel={t("settings.general.softer")}
        endLabel={t("settings.general.sharper")}
        value={shown.text}
        onChange={(text) => setDragged({ ...shown, text })}
        onDragEnd={() => setDragged(undefined)}
        onCommit={(text) => save({ ...shown, text })}
      />
      <div className="flex items-center justify-between gap-8 px-13 py-5">
        <WarningText>
          {lowestContrast(shown) < minimumContrast ? t("settings.general.hard_to_read") : null}
        </WarningText>
        <Button disabled={equal(shown, initial)} onClick={() => save(initial)}>
          {t("settings.general.reset_appearance")}
        </Button>
      </div>
    </Card>
  );
}
