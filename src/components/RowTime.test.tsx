import { render, screen } from "@testing-library/react";
import { expect, it } from "vitest";
import { I18nProvider } from "@/i18n";
import { RowTime } from "./RowTime";

it("shows the short time and a localized tooltip on the identified time element", () => {
  const time = Date.parse("2027-01-01T11:55:00Z");
  render(
    <I18nProvider tag="ja">
      <RowTime id="row-time" time={time} now={time + 300_000} />
    </I18nProvider>,
  );
  const element = screen.getByText("5分", { selector: "time" });
  expect(element.classList.contains("text-row-tertiary-text")).toBe(true);
  expect(element.id).toBe("row-time");
  expect(element.getAttribute("datetime")).toBe("2027-01-01T11:55:00.000Z");
  expect(element.title).toBe(
    new Intl.DateTimeFormat("ja", {
      dateStyle: "medium",
      timeStyle: "short",
      hourCycle: "h23",
    }).format(time),
  );
});
