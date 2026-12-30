export function currentSelection(ids: readonly string[], selected: string | null): string | null {
  if (selected !== null && ids.includes(selected)) return selected;
  return ids.find((id) => id.startsWith("pr:")) ?? null;
}

export function nextSelection(
  ids: readonly string[],
  selected: string | null,
  step: number,
): string | null {
  const index = selected === null ? -1 : ids.indexOf(selected);
  return ids[Math.max(0, index + step)] ?? selected;
}
