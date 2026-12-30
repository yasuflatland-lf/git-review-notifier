import type { ReactNode } from "react";

// Keep elements in the order specified by the catalog, including nested joins.
export function messageSlots(template: string, slots: Record<string, ReactNode>) {
  return template
    .split(/(\{\w+\})/)
    .map((part) => (Object.hasOwn(slots, part) ? slots[part] : part));
}

export function joinWith<T>(items: readonly T[], join: (first: T, next: T) => T): T | null {
  if (items.length === 0) return null;
  const [first, ...rest] = items;
  return rest.reduce((acc, next) => join(acc, next), first);
}

export function joinMessages(template: string, items: readonly ReactNode[]): ReactNode {
  return joinWith(items, (first, next) =>
    messageSlots(template, { "{first}": first, "{next}": next }),
  );
}
