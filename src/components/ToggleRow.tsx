import { type ReactNode, useId } from "react";
import { Switch } from "./ui/switch";

type Props = {
  name: ReactNode;
  secondLine?: ReactNode;
  value: boolean;
  onChange: (value: boolean) => void;
  beforeName?: ReactNode;
  afterSwitch?: ReactNode;
  icon?: ReactNode;
};

export function ToggleRow({
  name,
  secondLine,
  value,
  onChange,
  icon,
  beforeName,
  afterSwitch,
}: Props) {
  const label = useId();
  const description = useId();
  return (
    <div
      data-detail={secondLine != null}
      className="flex min-h-34 items-center gap-8 px-13 py-5 text-13 data-[detail=true]:min-h-55"
    >
      {beforeName}
      {icon && (
        <span aria-hidden className="shrink-0 text-row-secondary-text [&>svg]:size-13">
          {icon}
        </span>
      )}
      <div className="min-w-1 flex-1">
        <div id={label} className="truncate font-medium">
          {name}
        </div>
        {secondLine != null && (
          <div id={description} className="truncate text-11 text-row-secondary-text">
            {secondLine}
          </div>
        )}
      </div>
      <Switch
        aria-labelledby={label}
        aria-describedby={secondLine != null ? description : undefined}
        checked={value}
        onCheckedChange={onChange}
      />
      {afterSwitch}
    </div>
  );
}
