import type { ReactNode } from "react";

// Keep elements in the order specified by the catalog, including nested joins.
export function messageSlots(template: string, slots: Record<string, ReactNode>) {
  return template
    .split(/(\{\w+\})/)
    .map((part) => (Object.hasOwn(slots, part) ? slots[part] : part));
}
export function joinMessages(template: string, items: ReactNode[]) {
  return items.reduce((first, next) =>
    messageSlots(template, { "{first}": first, "{next}": next }),
  );
}
