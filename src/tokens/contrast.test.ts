// @vitest-environment node
import { expect, test } from "vitest";
import { contrastRatio, over, parsePaint, type Rgb } from "./contrast";

const black: Rgb = [0, 0, 0];
const white: Rgb = [255, 255, 255];
const blue: Rgb = [11, 95, 217];

test("black on white has a contrast ratio of 21", () => {
  expect(contrastRatio(black, white)).toBe(21);
});

test("a color on itself has a contrast ratio of 1", () => {
  expect(contrastRatio(blue, blue)).toBe(1);
});

test("swapping the colors preserves the contrast ratio", () => {
  expect(contrastRatio(white, blue)).toBe(contrastRatio(blue, white));
});

test("white at 50% over black keeps fractional channels", () => {
  expect(over(black, parsePaint("rgba(255, 255, 255, 0.5)"))).toEqual([127.5, 127.5, 127.5]);
});

test("short and long hex forms give the same white", () => {
  expect(parsePaint("#fff")).toEqual(parsePaint("#ffffff"));
});

test("an unknown color format throws", () => {
  expect(() => parsePaint("white")).toThrow();
});
