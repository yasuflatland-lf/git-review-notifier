import type { ReactNode } from "react";
import { titleBarDrag } from "@/lib/title-bar";

type Props = { title: ReactNode; tools?: ReactNode; children: ReactNode };

export function SettingsPage({ title, tools, children }: Props) {
  return (
    <section className="flex h-full min-w-1 flex-1 flex-col overflow-hidden">
      <header {...titleBarDrag()} className="shrink-0 px-21 pt-13 pb-13">
        <div className="flex min-h-34 items-center gap-13">
          <h2 className="shrink-0 select-none text-15 font-semibold">{title}</h2>
          {tools && <div className="flex min-w-1 flex-1 justify-end">{tools}</div>}
        </div>
      </header>
      <div className="flex flex-1 flex-col gap-21 overflow-y-auto px-21 pb-21 [&>*]:shrink-0">
        {children}
      </div>
    </section>
  );
}
