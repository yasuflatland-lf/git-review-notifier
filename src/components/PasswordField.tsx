import { useId } from "react";
import { Input } from "./ui/input";

type Props = {
  label: string;
  value: string;
  onChange: (value: string) => void;
};

export function PasswordField({ label, value, onChange }: Props) {
  const id = useId();
  return (
    <label htmlFor={id} className="flex flex-col gap-5 text-11 font-medium text-row-secondary-text">
      {label}
      <Input
        id={id}
        type="password"
        autoComplete="off"
        spellCheck={false}
        value={value}
        onChange={(event) => onChange(event.currentTarget.value)}
      />
    </label>
  );
}
