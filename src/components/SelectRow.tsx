import { type ReactNode, useId } from "react";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./ui/select";

type Props = {
  name: ReactNode;
  options: readonly { value: string; label: string }[];
  value: string;
  onChange: (value: string) => void;
  icon?: ReactNode;
};

export function SelectRow({ name, options, value, onChange, icon }: Props) {
  const label = useId();
  return (
    <div className="flex min-h-34 items-center gap-8 px-13 text-13">
      {icon && (
        <span aria-hidden className="shrink-0 text-row-secondary-text [&>svg]:size-13">
          {icon}
        </span>
      )}
      <span id={label} className="min-w-1 flex-1 truncate font-medium">
        {name}
      </span>
      <Select value={value} onValueChange={onChange}>
        <SelectTrigger aria-labelledby={label} className="shrink-0">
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
