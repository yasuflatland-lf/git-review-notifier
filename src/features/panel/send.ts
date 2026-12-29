export function send(command: Promise<void>) {
  void command.catch((error) => console.error(error));
}
