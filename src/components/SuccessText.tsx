import { Check } from "lucide-react";
import type { ReactNode } from "react";
import { AnnouncedText } from "./AnnouncedText";

export function SuccessText({ children }: { children?: ReactNode }) {
  return (
    <AnnouncedText icon={Check} className="text-success-text">
      {children}
    </AnnouncedText>
  );
}
