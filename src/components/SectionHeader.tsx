import type { ReactNode } from "react";
import { CollapsibleHeading } from "./CollapsibleHeading";
import { MutedMark } from "./MutedMark";

type Props = {
  name: string;
  count: number;
  collapsed: boolean;
  muted: boolean;
  selected: boolean;
  onToggle: () => void;
  onSelect?: () => void;
  children: ReactNode;
};
export function SectionHeader({ name, muted, ...props }: Props) {
  return (
    <CollapsibleHeading
      variant="section"
      label={name}
      beforeCount={muted ? <MutedMark /> : null}
      {...props}
    />
  );
}
