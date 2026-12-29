import { CircleCheck, Search } from "lucide-react";
import { Button } from "./Button";

type Props = {
  text: string;
  detail?: string;
  icon?: "check" | "search";
  button?: { label: string; onClick: () => void };
};
export function EmptyState({ text, button, detail, icon }: Props) {
  return (
    <div className="flex flex-col items-center gap-5 px-21 py-55 text-center text-15 font-semibold text-row-primary-text">
      {icon === "check" && (
        <CircleCheck aria-hidden className="mb-8 size-34 text-status-line-ready-text" />
      )}
      {icon === "search" && <Search aria-hidden className="mb-8 size-34 text-row-faint-text" />}
      <span className="wrap-anywhere">{text}</span>
      {detail && <small className="text-11 font-normal text-row-secondary-text">{detail}</small>}
      {button && (
        <Button type="button" onClick={button.onClick}>
          {button.label}
        </Button>
      )}
    </div>
  );
}
