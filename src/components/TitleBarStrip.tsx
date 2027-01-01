import { titleBarDrag, underTitleBar } from "@/lib/title-bar";

/** Leaves room for the macOS window buttons and drags the window. */
export function TitleBarStrip() {
  if (!underTitleBar()) return null;
  return (
    <div {...titleBarDrag()} className="shrink-0 pt-13">
      <div className="h-34" />
    </div>
  );
}
