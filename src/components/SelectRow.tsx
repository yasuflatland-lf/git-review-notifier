import { type ReactNode, useId } from "react";
import { RowIcon } from "./RowIcon";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./ui/select";

type Props = {
  name: ReactNode;
  secondLine?: ReactNode;
  options: readonly { value: string; label: string }[];
  value: string;
  onChange: (value: string) => void;
  icon?: ReactNode;
};

export function SelectRow({ name, secondLine, options, value, onChange, icon }: Props) {
  const label = useId();
  const description = useId();
  return (
    <div
      data-detail={secondLine != null}
      className="flex min-h-34 items-center gap-8 px-13 py-5 text-13 data-[detail=true]:min-h-55"
    >
      {icon && <RowIcon>{icon}</RowIcon>}
      <div className="min-w-1 flex-1">
        <div id={label} className="truncate font-medium">
          {name}
        </div>
        {secondLine != null && (
          <div id={description} className="wrap-anywhere text-11 text-row-secondary-text">
            {secondLine}
          </div>
        )}
      </div>
      <Select value={value} onValueChange={onChange}>
        <SelectTrigger
          aria-labelledby={label}
          aria-describedby={secondLine != null ? description : undefined}
          className="shrink-0"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {options.map((option) => (
            <SelectItem key={option.value} value={option.value}>
              {option.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}
