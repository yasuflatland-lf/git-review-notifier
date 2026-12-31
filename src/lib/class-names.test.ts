// @vitest-environment node
import * as fc from "fast-check";
import { expect, test } from "vitest";
import { arbitraryValueLines } from "../../scripts/check-classes";
import { cn } from "./class-names";

test("the later of two type sizes wins and the color class stays", () => {
  const size = fc.constantFrom("11", "13", "15", "18", "21");
  const color = fc.constantFrom("text-button-text", "text-input-text", "text-row-secondary-text");
  return fc.assert(
    fc.property(size, size, color, color, (a, b, colorA, colorB) => {
      expect(cn(`text-${a} ${colorA}`, `text-${b} ${colorB}`)).toBe(`text-${b} ${colorB}`);
    }),
  );
});

test("the later of two radii wins", () => {
  const radius = fc.constantFrom("3", "5", "8", "13");
  return fc.assert(
    fc.property(radius, radius, (a, b) => {
      expect(cn(`rounded-${a}`, `rounded-${b}`)).toBe(`rounded-${b}`);
    }),
  );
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
