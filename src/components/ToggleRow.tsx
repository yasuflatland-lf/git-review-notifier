import { type ReactNode, useId } from "react";
import { SettingsRow } from "./SettingsRow";
import { Switch } from "./ui/switch";

type Props = {
  name: ReactNode;
  switchLabel?: string;
  secondLine?: ReactNode;
  value: boolean;
  onChange: (value: boolean) => void;
  beforeName?: ReactNode;
  afterSwitch?: ReactNode;
  icon?: ReactNode;
};

export function ToggleRow({
  name,
  switchLabel,
  secondLine,
  value,
  onChange,
  icon,
  beforeName,
  afterSwitch,
}: Props) {
  const action = useId();
  const label = useId();
  const description = useId();
  return (
    <SettingsRow
      label={name}
      labelId={label}
      description={secondLine}
      descriptionId={description}
      icon={icon}
      before={beforeName}
    >
      <span id={action} hidden>
        {switchLabel}
      </span>
      <Switch
        title={switchLabel}
        aria-labelledby={switchLabel ? `${action} ${label}` : label}
        aria-describedby={secondLine != null ? description : undefined}
        checked={value}
        onCheckedChange={onChange}
      />
      {afterSwitch}
    </SettingsRow>
  );
}
