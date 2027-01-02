import { expect, test } from "vitest";
import { minimumContrast } from "./contrast";
import { applyDarkAppearance, darkColors, lowestContrast } from "./darkAppearance";

const defaults = { background: 50, text: 50 };

test("the middle levels give the default dark colors and contrast", () => {
  expect(darkColors(defaults)).toMatchObject({
    background: "#333437",
    selected: "#224375",
    "neutral-selected": "#4c4d50",
    blocked: "#ff9c96",
    "text-primary": "rgba(255, 255, 255, 0.910)",
    "text-secondary": "rgba(255, 255, 255, 0.801)",
    "text-tertiary": "rgba(255, 255, 255, 0.619)",
  });
  expect(lowestContrast(defaults)).toBeCloseTo(4.73, 2);
});

test("the endpoints range from black to gray and from translucent to opaque white", () => {
  expect(darkColors({ background: 0, text: 0 })).toMatchObject({
    background: "#000000",
    "text-primary": "rgba(255, 255, 255, 0.460)",
  });
  expect(darkColors({ background: 100, text: 100 })).toMatchObject({
    background: "#9c9da0",
    "text-primary": "#ffffff",
    placeholder: "#ffffff",
  });
});

test("rounds interpolated colors only after deriving the secondary opacity", () => {
  expect(darkColors({ background: 51, text: 51 })).toMatchObject({
    background: "#353639",
    placeholder: "rgba(255, 255, 255, 0.676)",
    "text-primary": "rgba(255, 255, 255, 0.912)",
    "text-secondary": "rgba(255, 255, 255, 0.802)",
  });
});

test("one step crosses the contrast threshold on either scale", () => {
  expect(lowestContrast({ background: 55, text: 50 })).toBeGreaterThanOrEqual(minimumContrast);
  expect(lowestContrast({ background: 56, text: 50 })).toBeLessThan(minimumContrast);
  expect(lowestContrast({ background: 50, text: 46 })).toBeGreaterThanOrEqual(minimumContrast);
  expect(lowestContrast({ background: 50, text: 45 })).toBeLessThan(minimumContrast);
});

test("applying the levels sets exactly the dark variables on the root", () => {
  const { style } = document.documentElement;
  const before = style.cssText;
  const levels = { background: 23, text: 65 };
  try {
    style.cssText = "";
    applyDarkAppearance(levels);
    const colors = Object.entries(darkColors(levels));
    expect(style.length).toBe(colors.length);
    for (const [name, value] of colors) {
      expect(style.getPropertyValue(`--dark-${name}`)).toBe(value);
    }
  } finally {
    style.cssText = before;
  }
});
