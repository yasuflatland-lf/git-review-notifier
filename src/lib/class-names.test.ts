import { expect, test } from "vitest";
import { arbitraryValueLines } from "../../scripts/check-classes";
import { cn } from "./class-names";

test("type and color merge independently", () => {
  expect(cn("text-13 text-button-text", "text-11 text-input-text")).toBe("text-11 text-input-text");
});

test("arbitrary variants are allowed, arbitrary values are rejected", () => {
  const variant = "data-[state=open]:";
  expect(
    arbitraryValueLines(
      `${variant}flex [&>svg]:size-13 group-data-[state=open]/menu:flex [&[data-open]]:flex`,
    ),
  ).toEqual([]);
  // Keep invalid examples out of the Tailwind source scan.
  for (const [utility, value] of [
    ["p", "[7px]"],
    ["w", "(--x)"],
    ["bg-panel-bg/", "[.2]"],
    ["text-button-text/", "(--alpha)"],
    ["[mask", "type:alpha]"],
  ]) {
    const candidate = utility + (utility.endsWith("/") ? "" : "-") + value;
    expect(arbitraryValueLines(`\n${variant}${candidate}`), candidate).toEqual([2]);
  }
});
