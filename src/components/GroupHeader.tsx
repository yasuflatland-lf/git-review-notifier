import type { ReactNode } from "react";
import { useT } from "@/i18n";
import type { RepositoryNameDto } from "@/ipc/generated/RepositoryNameDto";
import type { SeriesProgressDto } from "@/ipc/generated/SeriesProgressDto";
import { CollapsibleHeading } from "./CollapsibleHeading";
import { ProgressPie } from "./ProgressPie";
import { repositoryName } from "./rowIds";
import { Tag } from "./Tag";

type Props = {
  groupKey: string;
  count?: number;
  progress?: SeriesProgressDto | null;
  repository: RepositoryNameDto | null;
  collapsed: boolean;
  selected: boolean;
  onToggle: () => void;
  onSelect?: () => void;
  children: ReactNode;
};
export function GroupHeader({ groupKey, count, progress, repository, ...props }: Props) {
  const t = useT();
  return (
    <CollapsibleHeading
      variant="group"
      beforeLabel={progress && <ProgressPie {...progress} />}
      label={groupKey}
      beforeCount={count !== undefined ? <Tag>{t("row.group_count", { count })}</Tag> : undefined}
      afterCount={
        repository && (
          <span className="ml-auto truncate text-11 font-normal text-row-secondary-text">
            {repositoryName(repository)}
          </span>
        )
      }
      {...props}
    />
  );
}
