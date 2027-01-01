import type { ReactNode } from "react";
import type { RepositoryNameDto } from "@/ipc/generated/RepositoryNameDto";
import { CollapsibleHeading } from "./CollapsibleHeading";
import { repositoryName } from "./rowIds";

type Props = {
  groupKey: string;
  count?: number;
  repository: RepositoryNameDto | null;
  collapsed: boolean;
  selected: boolean;
  onToggle: () => void;
  onSelect?: () => void;
  children: ReactNode;
};
export function GroupHeader({ groupKey, repository, ...props }: Props) {
  return (
    <CollapsibleHeading
      variant="group"
      label={groupKey}
      afterCount={
        repository && (
          <span className="ml-auto truncate text-11 font-normal text-row-secondary-text in-data-selected:text-row-selected-secondary-text">
            {repositoryName(repository)}
          </span>
        )
      }
      {...props}
    />
  );
}
