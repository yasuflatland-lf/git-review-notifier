export function observe<T>(
  read: () => Promise<T>,
  subscribe: (listener: (state: T) => void) => () => void,
  update: (state: T) => void,
) {
  let acceptInitial = true;
  const unsubscribe = subscribe((state) => {
    acceptInitial = false;
    update(state);
  });
  read().then((state) => {
    if (acceptInitial) update(state);
  });
  return () => {
    acceptInitial = false;
    unsubscribe();
  };
}
