const counts = ["3", "2", "1", "1"];

export function setupDemo(demo: HTMLElement): void {
  const buttons = demo.querySelectorAll<HTMLButtonElement>("button[data-example]");
  const tray = demo.querySelector("[data-tray]");
  const count = demo.querySelector("[data-count]");
  const icon = demo.querySelector<HTMLImageElement>("[data-icon]");
  const heading = demo.querySelector("[data-heading]");
  const message = demo.querySelector("[data-message]");
  if (!tray || !count || !icon || !heading || !message) return;

  buttons.forEach((button, index) => {
    const { src, title, body } = button.dataset;
    if (!src || !title || !body) return;

    button.addEventListener("click", () => {
      for (const item of buttons) {
        item.setAttribute("aria-pressed", String(item === button));
      }
      icon.src = src;
      heading.textContent = title;
      message.textContent = body;
      count.textContent = counts[index];
      tray.classList.toggle("seen", index !== 0);
    });
  });
}
