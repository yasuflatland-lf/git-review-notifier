import type { ReactNode } from "react";
import { Tabs, TabsList, TabsTrigger } from "./ui/tabs";

type Props<T> = {
  options: readonly { value: T; label: ReactNode }[];
  value: T;
  onChange: (value: T) => void;
};

export function SegmentedControl<T>({ options, value, onChange }: Props<T>) {
  const selected = options.findIndex((option) => Object.is(option.value, value));
  return (
    <Tabs
      value={String(selected)}
      onValueChange={(index) => onChange(options[Number(index)].value)}
    >
      <TabsList>
        {options.map(({ label }, index) => {
          const id = String(index);
          return (
            <TabsTrigger key={id} value={id} aria-controls={undefined}>
              {label}
            </TabsTrigger>
          );
        })}
      </TabsList>
    </Tabs>
  );
}
