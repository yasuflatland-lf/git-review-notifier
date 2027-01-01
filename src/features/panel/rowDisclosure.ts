export type Disclosure = { open: ReadonlySet<string>; following: boolean };

export const allClosed: Disclosure = { open: new Set(), following: false };

export function openRow(state: Disclosure, id: string): Disclosure {
  return { open: new Set(state.open).add(id), following: true };
}

export function closeRow(state: Disclosure, id: string): Disclosure {
  const open = new Set(state.open);
  open.delete(id);
  return { open, following: false };
}

export function settle(state: Disclosure): Disclosure {
  return state.following ? { ...state, following: false } : state;
}

export function toggleRow(state: Disclosure, id: string): Disclosure {
  return state.open.has(id) ? closeRow(state, id) : settle(openRow(state, id));
}

export function step(state: Disclosure, from: string | null, to: string | null): Disclosure {
  if (from === to || (!state.following && !(from && state.open.has(from)))) return state;
  const open = new Set(state.open);
  if (from) open.delete(from);
  if (to) open.add(to);
  return { open, following: true };
}
