import { cn } from "@/lib/class-names";

export const pressed = "cursor-pointer active:inset-ring-2 active:inset-ring-button-pressed-ring";
export const selection =
  "bg-row-selected-bg text-row-selected-text inset-ring-1 inset-ring-row-selection-ring";
export const selectedBadge =
  "bg-action-badge-selected-bg text-action-badge-selected-text inset-ring-1 inset-ring-action-badge-selected-ring";
export const heading = "flex w-full items-center gap-5 px-8 text-left font-semibold";
export function countBadge(selected: boolean) {
  return cn(
    "min-w-21 shrink-0 rounded-13 px-5 text-center text-11 font-normal tabular-nums",
    selected
      ? "bg-count-pill-selected-bg text-count-pill-selected-text inset-ring-1 inset-ring-count-pill-selected-ring"
      : "bg-count-pill-bg text-count-pill-text",
  );
}
