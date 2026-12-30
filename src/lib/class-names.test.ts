// @vitest-environment node
import { expect, test } from "vitest";
import { arbitraryValueLines } from "../../scripts/check-classes";
import { cn } from "./class-names";

test("type and color merge independently", () => {
  expect(cn("text-13 text-button-text", "text-11 text-input-text")).toBe("text-11 text-input-text");
});

test("the last radius wins", () => {
  expect(cn("rounded-5", "rounded-8")).toBe("rounded-8");
});

test("ordinary code and issue titles are not utilities", () => {
  expect(
    arbitraryValueLines(
      [
        "/JIRA-" + "[0-9]+/",
        "PLA-" + "[482] Extract",
        "ABC-" + "[{n}/{total}]",
        "// docs/" + "[name]",
        "feature/" + "[{id}]",
      ].join("\n"),
    ),
  ).toEqual([]);
});

test("CSS @apply checks the last class before a semicolon", () => {
  const css = ["  @apply p-" + "[7px];", "@apply flex min-" + "[400px]:flex; }"].join("\n");
  expect(arbitraryValueLines(css, "css")).toEqual([1, 2]);
});

test("state selectors are allowed, arbitrary values and conditions are rejected", () => {
  const variant = "data-[state=open]:";
  expect(
    arbitraryValueLines(
      `${variant}flex aria-[checked=true]:flex [&>svg]:size-13 group-data-[state=open]/menu:flex [&[data-open]]:flex`,
    ),
  ).toEqual([]);
  // Keep invalid examples out of the Tailwind source scan.
  for (const [utility, value] of [
    ["min-[", "400px]:flex"],
    ["max-[", "377px]:p-5"],
    ["@min-[", "400px]:flex"],
    ["@max-[", "400px]:flex"],
    ["@[", "400px]:flex"],
    ["[@media", "(min-width:900px)]:flex"],
    ["supports-[", "display:grid]:flex"],
    ["not-supports-[", "display:grid]:flex"],
    ["p-", "[7px]"],
    ["w-", "(--x)"],
    ["bg-panel-bg/", "[.2]"],
    ["text-button-text/", "(--alpha)"],
    ["[mask-", "type:alpha]"],
  ]) {
    const candidate = utility + value;
    expect(arbitraryValueLines(candidate), candidate).toEqual([1]);
    expect(arbitraryValueLines(`\n${variant}${candidate}`), candidate).toEqual([2]);
  }
});
