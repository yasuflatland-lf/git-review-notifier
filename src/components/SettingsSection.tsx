import { type ReactNode, useId } from "react";
import { Caption } from "./Caption";

type Props = { heading: ReactNode; note?: ReactNode; children: ReactNode };

export function SettingsSection({ heading, note, children }: Props) {
  const id = useId();
  return (
    <section aria-labelledby={id} className="flex flex-col gap-5">
      <div>
        <h3 id={id} className="text-13 font-semibold">
          {heading}
        </h3>
        {note != null && (
          <Caption as="div" className="mt-2">
            {note}
          </Caption>
        )}
      </div>
      {children}
    </section>
  );
}
