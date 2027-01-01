import { fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { I18nProvider } from "@/i18n";
import { dragRegions, showWindow } from "@/testing/title-bar";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import { ErrorBoundary } from "./ErrorBoundary";

const originalLang = document.documentElement.lang;

afterEach(() => {
  document.documentElement.lang = originalLang;
  vi.unstubAllGlobals();
});

function BrokenScreen(): never {
  throw new Error("Render failed");
}

test.each([
  ["en", en],
  ["ja", ja],
] as const)("shows the failure banner and reloads the window in %s", (tag, messages) => {
  document.documentElement.lang = tag;
  const reload = vi.fn();
  vi.stubGlobal("location", { reload });
  render(
    <ErrorBoundary>
      <BrokenScreen />
    </ErrorBoundary>,
    { onCaughtError: vi.fn() },
  );
  const alert = screen.getByRole("alert");
  expect(alert.textContent).toContain(messages["banner.screen_failed"]);
  fireEvent.click(within(alert).getByRole("button", { name: messages["banner.reload"] }));
  expect(reload).toHaveBeenCalledTimes(1);
});

test.each([
  ["settings", 1],
  ["panel", 0],
] as const)("the failed %s screen on macOS has %i drag strip", (window, count) => {
  showWindow(window, "macos");
  render(
    <ErrorBoundary>
      <BrokenScreen />
    </ErrorBoundary>,
    { onCaughtError: vi.fn() },
  );
  screen.getByRole("alert");
  expect(dragRegions()).toHaveLength(count);
});

test("renders a working screen unchanged", () => {
  render(
    <ErrorBoundary>
      <main />
    </ErrorBoundary>,
  );
  expect(screen.getByRole("main")).toBeTruthy();
});

test("I18nProvider sets the document language on mount and when the tag changes", () => {
  const { rerender } = render(<I18nProvider tag="ja">{null}</I18nProvider>);
  expect(document.documentElement.lang).toBe("ja");
  rerender(<I18nProvider tag="en">{null}</I18nProvider>);
  expect(document.documentElement.lang).toBe("en");
});
