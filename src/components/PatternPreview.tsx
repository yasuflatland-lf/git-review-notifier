import { Layers } from "lucide-react";
import { Fragment } from "react";
import { useT } from "@/i18n";
import type { PatternPreviewDto } from "@/ipc/generated/PatternPreviewDto";
import { tintRanges } from "./PatternField";

type Props = { preview: PatternPreviewDto; dimmed: boolean };

export function PatternPreview({ preview, dimmed }: Props) {
  const t = useT();
  const { outcome } = preview;
  if (outcome.kind === "rejected") return null;
  return (
    <div
      data-dimmed={dimmed}
      className="divide-y divide-panel-separator text-13 data-[dimmed=true]:opacity-45 [&>div]:px-8 [&>div]:py-5"
    >
      {outcome.groups.length === 0 && <div>{t("settings.grouping.empty")}</div>}
      {outcome.groups.map(({ key, label, members }) => (
        <Fragment key={key}>
          <div className="flex items-center gap-5 font-semibold">
            <Layers aria-hidden className="size-13 shrink-0 text-row-faint-text" />
            {t("settings.grouping.group", { count: members.length, group: label })}
          </div>
          {members.map(({ url, title }) => (
            <div key={url}>
              <div className="ml-13 truncate pl-5">
                {tintRanges(title.text, title.ranges, "bg-search-highlight-bg")}
              </div>
            </div>
          ))}
        </Fragment>
      ))}
      <div className="text-11 text-row-secondary-text">
        {t("settings.grouping.unmatched", { count: outcome.unmatched })}
      </div>
    </div>
  );
}
