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
  read()
    .then((state) => {
      if (acceptInitial) update(state);
    })
    .catch((error) => console.error(error));
  return () => {
    acceptInitial = false;
    unsubscribe();
  };
}
