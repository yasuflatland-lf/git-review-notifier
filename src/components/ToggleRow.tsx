import { type ReactNode, useId } from "react";
import { RowIcon } from "./RowIcon";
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
    <div
      data-detail={secondLine != null}
      className="flex min-h-34 items-center gap-8 px-13 py-5 text-13 data-[detail=true]:min-h-55"
    >
      {beforeName}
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
    </div>
  );
}
