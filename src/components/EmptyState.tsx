import { Button } from "./ui/button";

type Props = { text: string; button?: { label: string; onClick: () => void } };
export function EmptyState({ text, button }: Props) {
  return (
    <div className="flex flex-col items-center gap-5 px-21 py-55 wrap-anywhere text-center text-15 font-semibold text-row-primary-text">
      {text}
      {button && (
        <Button type="button" onClick={button.onClick}>
          {button.label}
        </Button>
      )}
    </div>
  );
}
