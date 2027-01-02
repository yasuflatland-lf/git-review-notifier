import { contrastRatio, over, type Paint, parsePaint, type Rgb } from "./contrast";

/** Whole numbers from 0 to 100. */
export type DarkLevels = { background: number; text: number };

const positions = [0, 30, 72, 156];
const white: Rgb = [255, 255, 255];

function cssColor(rgb: Rgb, alpha = 1) {
  if (alpha === 1) return `#${rgb.map((c) => c.toString(16).padStart(2, "0")).join("")}`;
  const opacity = Math.round(alpha * 1000) / 1000;
  return `rgba(${rgb.join(", ")}, ${opacity.toFixed(3)})`;
}

export type DarkColorName = keyof ReturnType<typeof darkColors>;

export function darkColors({ background, text }: DarkLevels) {
  const position = background <= 50 ? (background / 50) * 51 : 51 + ((background - 50) / 50) * 105;
  const i = position <= positions[1] ? 0 : position <= positions[2] ? 1 : 2;
  const fraction = (position - positions[i]) / (positions[i + 1] - positions[i]);
  const mix = (a: number, b: number) => a + (b - a) * fraction;
  function opacity(...values: [number, number, number, number]) {
    return mix(values[i], values[i + 1]);
  }
  function channels(...colors: [string, string, string, string]): Rgb {
    const a = parsePaint(colors[i]).rgb;
    const b = parsePaint(colors[i + 1]).rgb;
    const channel = (n: number) => Math.round(mix(a[n], b[n]));
    return [channel(0), channel(1), channel(2)];
  }

  const blocked = channels("#ff8078", "#ff8078", "#ffb8b3", "#ffe3e1");
  const primary = text <= 50 ? 0.46 + (0.45 * text) / 50 : 0.91 + (0.09 * (text - 50)) / 50;
  return {
    background: cssColor(channels("#000000", "#1e1f22", "#48494c", "#9c9da0")),
    selected: cssColor(channels("#102748", "#183560", "#2c5089", "#3a66ab")),
    "neutral-selected": cssColor(channels("#202124", "#3b3c3f", "#5c5d60", "#b4b5b8")),
    "review-requested": cssColor(channels("#82b4ff", "#82b4ff", "#aaccff", "#d9e8ff")),
    "changes-requested": cssColor(channels("#f5cd47", "#f5cd47", "#f5cd47", "#ffeaa8")),
    replied: cssColor(channels("#b9a2ff", "#b9a2ff", "#d1c2ff", "#ebe4ff")),
    approved: cssColor(channels("#5ad487", "#5ad487", "#7edda1", "#d0f5dd")),
    blocked: cssColor(blocked),
    placeholder: cssColor(white, opacity(0.56, 0.56, 0.77, 1)),
    "control-active": cssColor(white, opacity(0.17, 0.17, 0.1, 0.1)),
    pressed: cssColor(white, opacity(0.22, 0.22, 0.12, 0.12)),
    "failure-fill": cssColor(blocked, opacity(0.12, 0.12, 0.06, 0.06)),
    "search-highlight": cssColor(parsePaint("#f2c14e").rgb, opacity(0.16, 0.16, 0.08, 0.08)),
    "text-primary": cssColor(white, primary),
    "text-secondary": cssColor(white, primary * 0.88),
    "text-tertiary": cssColor(white, primary * 0.68),
  };
}

/** Check the same rounded colors the browser receives. */
export function lowestContrast(levels: DarkLevels): number {
  const colors = darkColors(levels);
  const paint = (name: DarkColorName) => parsePaint(colors[name]);
  const base = paint("background").rgb;
  const hover = over(base, { rgb: white, alpha: 0.06 });
  const card = hover;
  const rows = [base, hover, paint("selected").rgb];
  const neutral = paint("neutral-selected");
  const preview = [card, over(card, neutral)];
  const muted = { rgb: white, alpha: 0.08 };
  const field = over(base, muted);
  const cardField = over(card, muted);
  const review = paint("review-requested");
  const slot = { ...review, alpha: 0.16 };
  const active = paint("control-active");
  const failure = over(base, paint("failure-fill"));
  const buttons = [base, card, failure];
  const allButtons = [...buttons, hover, over(card, neutral)];
  const layer = (bases: Rgb[], fill: Paint) => bases.map((bg) => over(bg, fill));
  const shared = [...rows, ...preview];
  const text = [...shared, ...layer(shared, paint("search-highlight")), field];
  const ratios = (ink: Paint, backgrounds: Rgb[]) =>
    backgrounds.map((bg) => contrastRatio(bg, over(bg, ink)));
  return Math.min(
    ...ratios(paint("text-primary"), [
      ...text,
      ...layer(rows, muted),
      over(hover, neutral),
      cardField,
      over(field, slot),
      over(cardField, slot),
      over(field, active),
      ...layer(allButtons, muted),
      ...layer(allButtons, paint("pressed")),
      ...layer(buttons, active),
    ]),
    ...ratios(paint("text-secondary"), text),
    ...ratios(paint("text-tertiary"), rows),
    ...ratios(paint("placeholder"), [field]),
    ...ratios(review, rows),
    ...ratios(paint("changes-requested"), rows),
    ...ratios(paint("replied"), rows),
    ...ratios(paint("approved"), [...rows, card]),
    ...ratios(paint("blocked"), [...rows, failure, card]),
  );
}

export function applyDarkAppearance(levels: DarkLevels): void {
  for (const [name, value] of Object.entries(darkColors(levels))) {
    document.documentElement.style.setProperty(`--dark-${name}`, value);
  }
}
