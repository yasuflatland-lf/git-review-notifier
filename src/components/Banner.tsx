import { CircleAlert, Info } from "lucide-react";
import type { ReactNode } from "react";
import { Button } from "./Button";
import { selection } from "./listStyles";
import { Alert, AlertDescription } from "./ui/alert";

type Props = {
  kind: "notice" | "failure";
  text: ReactNode;
  button?: { label: ReactNode; onClick: () => void; selected?: boolean; onSelect?: () => void };
};

export function Banner({ kind, text, button }: Props) {
  const failure = kind === "failure";
  const Icon = failure ? CircleAlert : Info;
  return (
    <Alert role={failure ? "alert" : "status"} variant={failure ? "destructive" : "default"}>
      <Icon aria-hidden className="mt-2 shrink-0" />
      <AlertDescription>{text}</AlertDescription>
      {button && (
        <Button
          size="sm"
          data-selected={button.selected || undefined}
          onPointerMove={button.onSelect}
          className={button.selected ? `${selection} hover:bg-row-selected-bg` : undefined}
          onClick={button.onClick}
        >
          {button.label}
        </Button>
      )}
    </Alert>
  );
}
