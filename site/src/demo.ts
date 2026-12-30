const counts = ["3", "2", "1", ""];

export function setupDemo(demo: HTMLElement): void {
  const buttons = demo.querySelectorAll<HTMLButtonElement>("button[data-example]");
  const tray = demo.querySelector("[data-tray]");
  const count = demo.querySelector("[data-count]");
  const heading = demo.querySelector("[data-heading]");
  const message = demo.querySelector("[data-message]");
  const detail = demo.querySelector("[data-detail]");
  if (!tray || !count || !heading || !message || !detail) return;

  buttons.forEach((button, index) => {
    const { title, body } = button.dataset;
    const content = button.querySelector("template")?.content;
    if (!title || !body || !content) return;

    button.addEventListener("click", () => {
      for (const item of buttons) {
        item.setAttribute("aria-pressed", String(item === button));
      }
      heading.textContent = title;
      message.textContent = body;
      count.textContent = counts[index];
      tray.classList.toggle("seen", index !== 0);
      detail.replaceChildren(content.cloneNode(true));
    });
  });
}
