import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { I18nProvider } from "@/i18n";
import ja from "../../locales/ja.json";
import { ProgressPie } from "./ProgressPie";

test.each([
  ["en", "merged", "2 of 5 merged"],
  ["en", "reviewed", "2 of 5 reviewed"],
  ["ja", "merged", ja["row.progress_merged"]],
  ["ja", "reviewed", ja["row.progress_reviewed"]],
] as const)("labels the %s %s pie and its tooltip", (tag, kind, template) => {
  const name = template.replace("{done}", "2").replace("{total}", "5");
  render(
    <I18nProvider tag={tag}>
      <ProgressPie kind={kind} done={2} total={5} id="progress" />
    </I18nProvider>,
  );
  const pie = screen.getByRole("img", { name });
  expect(pie).toBeInstanceOf(SVGSVGElement);
  expect(pie.id).toBe("progress");
  expect(pie.querySelector("title")?.textContent).toBe(name);
  expect(pie.classList.contains(`text-progress-pie-${kind}`)).toBe(true);
});

test.each([
  [2, 5, 0, 2.64503, 3.64058],
  [3, 4, 1, -4.5, 0],
  [39, 40, 1, -0.70396, -4.4446],
])("draws a clockwise sector for %s of %s", (done, total, large, x, y) => {
  render(<ProgressPie kind="merged" done={done} total={total} />);
  const path = screen.getByRole("img").querySelector('path[data-slot="wedge"]');
  expect(path?.getAttribute("fill")).toBe("currentColor");
  expect(path?.getAttribute("stroke")).toBe("none");
  const arc = path
    ?.getAttribute("d")
    ?.match(/^M 0 0 L 0 -4\.5 A 4\.5 4\.5 0 ([01]) 1 (\S+) (\S+) Z$/);
  expect(Number(arc?.[1])).toBe(large);
  expect(Number(arc?.[2])).toBeCloseTo(x, 4);
  expect(Number(arc?.[3])).toBeCloseTo(y, 4);
});

test.each([5, 0])("draws just the ring at zero of %i", (total) => {
  render(<ProgressPie kind="merged" done={0} total={total} />);
  const pie = screen.getByRole("img");
  expect(pie.querySelector("circle")).toBeTruthy();
  expect(pie.querySelector('[data-slot="wedge"]')).toBeNull();
});

test.each([
  [6, 5],
  [1, 0],
])("draws the same full disc for %s of %s as for 5 of 5", (done, total) => {
  const { rerender } = render(<ProgressPie kind="merged" done={5} total={5} />);
  const wedge = () => screen.getByRole("img").querySelector('circle[data-slot="wedge"]');
  const full = wedge()?.outerHTML;
  expect(wedge()?.getAttribute("r")).toBe("4.5");
  expect(wedge()?.getAttribute("fill")).toBe("currentColor");
  expect(wedge()?.getAttribute("stroke")).toBe("none");
  rerender(<ProgressPie kind="merged" done={done} total={total} />);
  expect(wedge()?.outerHTML).toBe(full);
});

test("preserves non-finite counts in the accessible name and tooltip", () => {
  render(<ProgressPie kind="merged" done={NaN} total={Infinity} />);
  const name = "NaN of Infinity merged";
  const pie = screen.getByRole("img", { name });
  expect(pie.querySelector("title")?.textContent).toBe(name);
});

test.each([
  [2, NaN],
  [-1, 5],
  [2, -1],
  [NaN, 5],
  [2, Infinity],
  [Infinity, Infinity],
  [Number.MAX_VALUE / 2, Number.MAX_VALUE],
])("keeps geometry finite for %s of %s", (done, total) => {
  render(<ProgressPie kind="merged" done={done} total={total} />);
  for (const shape of screen.getByRole("img").querySelectorAll("circle, path")) {
    expect(shape.outerHTML).not.toMatch(/NaN|Infinity/);
  }
});
