/** Runs a command whose failure no screen shows. A rejection is logged with `console.error`. */
export function send(command: Promise<unknown>): void {
  void command.catch((error) => console.error(error));
}
