export type Rgb = readonly [number, number, number];
export type Paint = { rgb: Rgb; alpha: number };

/** The lowest contrast ratio the specification allows for text. */
export const minimumContrast = 4.5;

/** Reads `#rgb`, `#rrggbb` and `rgba(r, g, b, a)`. Throws on anything else. */
export function parsePaint(value: string): Paint {
  if (/^#[\da-f]{3}([\da-f]{3})?$/i.test(value)) {
    const hex = (value.length === 4 ? value.replace(/\w/g, "$&$&") : value).slice(1);
    const channel = (i: number) => Number.parseInt(hex.slice(i, i + 2), 16);
    return { rgb: [channel(0), channel(2), channel(4)], alpha: 1 };
  }
  if (value.startsWith("rgba(") && value.endsWith(")")) {
    const parts = value.slice(5, -1).split(",");
    if (parts.length === 4 && parts.every((part) => /^\s*(?:\d+|\d*\.\d+)\s*$/.test(part))) {
      const [r, g, b, alpha] = parts.map(Number);
      return { rgb: [r, g, b], alpha };
    }
  }
  throw new Error(value);
}

/** The color that results from painting over an opaque background. */
export function over(background: Rgb, { rgb, alpha }: Paint): Rgb {
  const channel = (i: number) => rgb[i] * alpha + background[i] * (1 - alpha);
  return [channel(0), channel(1), channel(2)];
}

function luminance(rgb: Rgb) {
  const [r, g, b] = rgb
    .map((channel) => channel / 255)
    .map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** The WCAG contrast ratio of two opaque colors, from 1 to 21. */
export function contrastRatio(a: Rgb, b: Rgb): number {
  const first = luminance(a);
  const second = luminance(b);
  return (Math.max(first, second) + 0.05) / (Math.min(first, second) + 0.05);
}
