import { type ReactNode, useId } from "react";
import { Caption } from "./Caption";
import { SettingsRow } from "./SettingsRow";
import { Slider } from "./ui/slider";

type Props = {
  name: ReactNode;
  startLabel: ReactNode;
  endLabel: ReactNode;
  value: number;
  onChange: (value: number) => void;
  onCommit: (value: number) => void;
  onDragEnd?: () => void;
  icon?: ReactNode;
};

export function SliderRow({
  name,
  startLabel,
  endLabel,
  value,
  onChange,
  onCommit,
  onDragEnd,
  icon,
}: Props) {
  const label = useId();
  return (
    <SettingsRow label={name} labelId={label} icon={icon}>
      <Caption>{startLabel}</Caption>
      <Slider
        aria-labelledby={label}
        className="w-slider"
        min={0}
        max={100}
        step={1}
        value={[value]}
        onLostPointerCapture={onDragEnd}
        onValueChange={([next]) => onChange(next)}
        onValueCommit={([next]) => onCommit(next)}
      />
      <Caption>{endLabel}</Caption>
    </SettingsRow>
  );
}
