import { type ReactNode, useId } from "react";
import { SettingsRow } from "./SettingsRow";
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
    <SettingsRow
      label={name}
      labelId={label}
      description={secondLine}
      descriptionId={description}
      icon={icon}
    >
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
    </SettingsRow>
  );
}
