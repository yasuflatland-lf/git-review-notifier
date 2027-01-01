import { TriangleAlert } from "lucide-react";
import type { ReactNode } from "react";
import { AnnouncedText } from "./AnnouncedText";

export function WarningText({ children }: { children?: ReactNode }) {
  return (
    <AnnouncedText icon={TriangleAlert} className="text-row-primary-text">
      {children}
    </AnnouncedText>
  );
}
