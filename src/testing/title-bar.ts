import { onTestFinished, vi } from "vitest";

const agents = { macos: "Macintosh", windows: "Windows NT 10.0" };

/** Makes the document look like the given window on the given OS until the test ends. */
export function showWindow(window: "panel" | "settings", platform: keyof typeof agents) {
  const agent = vi.spyOn(navigator, "userAgent", "get").mockReturnValue(agents[platform]);
  if (window === "settings") document.documentElement.dataset.window = "settings";
  onTestFinished(() => {
    agent.mockRestore();
    delete document.documentElement.dataset.window;
  });
}

/** Elements whose whole area drags the window. */
export function dragRegions() {
  return [...document.querySelectorAll('[data-tauri-drag-region="deep"]')];
}
