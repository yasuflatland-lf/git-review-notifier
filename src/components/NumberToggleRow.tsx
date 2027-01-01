import { type ReactNode, useId } from "react";
import { Caption } from "./Caption";
import { NumberField } from "./NumberField";
import { SettingsRow } from "./SettingsRow";
import { Switch } from "./ui/switch";

type Props = {
  name: ReactNode;
  secondLine?: ReactNode;
  unit: ReactNode;
  value: number;
  min: number;
  max: number;
  onCommit: (value: number) => void;
  on: boolean;
  onToggle: (on: boolean) => void;
  icon?: ReactNode;
};

export function NumberToggleRow({
  name,
  secondLine,
  unit,
  value,
  min,
  max,
  onCommit,
  on,
  onToggle,
  icon,
}: Props) {
  const label = useId();
  const unitId = useId();
  const description = useId();
  const describedBy = secondLine != null ? description : undefined;
  return (
    <SettingsRow
      label={name}
      labelId={label}
      description={secondLine}
      descriptionId={description}
      icon={icon}
    >
      <NumberField
        aria-labelledby={`${label} ${unitId}`}
        aria-describedby={describedBy}
        value={value}
        min={min}
        max={max}
        onCommit={onCommit}
        disabled={!on}
      />
      <Caption id={unitId}>{unit}</Caption>
      <Switch
        aria-labelledby={label}
        aria-describedby={describedBy}
        checked={on}
        onCheckedChange={onToggle}
      />
    </SettingsRow>
  );
}
