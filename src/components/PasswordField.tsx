import { type Ref, useId } from "react";
import { Input } from "./ui/input";

type Props = {
  ref?: Ref<HTMLInputElement>;
  readOnly?: boolean;
  label: string;
  value: string;
  onChange: (value: string) => void;
};

export function PasswordField({ ref, label, value, readOnly, onChange }: Props) {
  const id = useId();
  return (
    <label htmlFor={id} className="flex flex-col gap-5 text-11 font-medium text-row-secondary-text">
      {label}
      <Input
        ref={ref}
        readOnly={readOnly}
        id={id}
        type="password"
        autoComplete="off"
        spellCheck={false}
        value={value}
        onChange={(event) => onChange(event.currentTarget.value)}
        className="min-h-34"
      />
    </label>
  );
}
