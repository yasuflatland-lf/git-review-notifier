// @vitest-environment node
import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { compiler, sourceCandidates } from "../../scripts/check-classes";

const read = (path: string) => readFileSync(path, "utf8");
const css = read("src/tokens/theme.css");
function declarations(block: string) {
  return Object.fromEntries(
    [...block.matchAll(/--([\w-]+):\s*([^;]+);/g)].map(([, key, value]) => [
      key,
      value.replace(/\s+/g, " "),
    ]),
  );
}
const [raw, light, dark, reduced] = [...css.matchAll(/:root\s*\{([^}]+)\}/g)].map((match) =>
  declarations(match[1]),
);
const theme = declarations(
  [...css.matchAll(/@theme static\s*\{([^}]+)\}/g)].map((match) => match[1]).join("\n"),
);
const settings = declarations(
  css.match(/:root\[data-window="settings"\]\s*\{([^}]+)\}/)?.[1] ?? "",
);

test("spacing and type contain exactly the approved steps", () => {
  const scale = (prefix: string) =>
    Object.fromEntries(Object.entries(theme).filter(([key]) => key.startsWith(prefix)));
  expect(scale("spacing")).toEqual(
    Object.fromEntries([1, 2, 3, 5, 8, 13, 21, 34, 55, 89].map((n) => [`spacing-${n}`, `${n}px`])),
  );
  expect(scale("text-")).toEqual(
    Object.fromEntries(
      [
        [11, 18],
        [13, 21],
        [15, 24],
        [18, 29],
        [21, 34],
      ].flatMap(([size, height]) => [
        [`text-${size}`, `${size / 16}rem`],
        [`text-${size}--line-height`, `${height / 16}rem`],
      ]),
    ),
  );
});

test("both appearances define every meaning and resolve every reference", () => {
  expect(css).toContain("@media (prefers-color-scheme: dark)");
  expect(Object.keys(light).sort()).toEqual(Object.keys(dark).sort());
  for (const meanings of [light, dark]) {
    const tokens = { ...raw, ...meanings, ...theme };
    for (const value of Object.values({ ...theme, ...meanings })) {
      for (const [, key] of value.matchAll(/var\(--([\w-]+)\)/g)) {
        expect(tokens, key).toHaveProperty(key);
      }
    }
  }
});

test("slot chips use review-requested blue at 16% in both appearances", () => {
  expect(theme["color-pattern-field-slot-bg"]).toBe("var(--slot-fill)");
  for (const meanings of [light, dark]) {
    expect(meanings["slot-fill"]).toBe(
      "color-mix(in srgb, var(--action-review-requested) 16%, transparent)",
    );
  }
});

test("the panel surface is opaque in both appearances", () => {
  for (const [meanings, value] of [
    [light, "#f8f8fa"],
    [dark, "#1e1f22"],
  ] as const) {
    const surface = color("color-panel-bg", { ...raw, ...meanings, ...theme });
    expect(surface).toEqual(color("x", { x: value }));
  }
  expect(css).not.toContain("backdrop-filter");
});

test("the settings window selects in gray and keeps each part's normal color", () => {
  expect(theme["color-pattern-row-selected-bg"]).toBe("var(--neutral-selected)");
  expect(light["neutral-selected"]).toBe("var(--raw-gray-200)");
  expect(dark["neutral-selected"]).toBe("var(--raw-gray-700)");
  expect(settings).toEqual({
    "color-card-bg": "var(--card)",
    "color-button-pressed-bg": "var(--settings-pressed)",
    "color-row-selected-bg": "var(--neutral-selected)",
    "color-row-selection-ring": "var(--separator)",
  });
});

test("cards are white only in the light settings window", () => {
  expect(theme["color-card-bg"]).toBe("var(--hover)");
  expect(light.card).toBe("var(--raw-white)");
  expect(dark.card).toBe("var(--raw-white-a06)");
});

test("an open list keeps the accent highlight", () => {
  expect(theme["color-select-item-active-bg"]).toBe("var(--primary)");
  expect(theme["color-select-item-active-text"]).toBe("var(--on-primary)");
  expect(theme["color-select-item-ring"]).toBe("var(--on-primary-ring)");
  expect(theme["color-button-primary-bg"]).toBe("var(--primary)");
});

test("the body paints no background", () => {
  const body = css.match(/body\s*\{([^}]+)\}/)?.[1];
  expect(body).toBeDefined();
  expect(body).not.toMatch(/bg-|background/);
});

test("pressed buttons use the appearance-specific fill", () => {
  expect(theme["color-button-pressed-bg"]).toBe("var(--pressed)");
  expect(light.pressed).toBe("var(--raw-black-a16)");
  expect(dark.pressed).toBe("var(--raw-white-a30)");
});

test("selection is a pale fill with a blue ring", () => {
  const value = (key: string, meanings: Record<string, string>) =>
    color(key, { ...raw, ...meanings, ...theme });
  for (const [meanings, fill, ring] of [
    [light, "#dce6f6", "#0b5fd9"],
    [dark, "#183560", "#77adff"],
  ] as const) {
    expect(value("color-row-selected-bg", meanings)).toEqual(color("x", { x: fill }));
    expect(value("color-row-selection-ring", meanings)).toEqual(color("x", { x: ring }));
  }
});

test("avatar initials keep their usual colors on selection", () => {
  expect(theme["color-avatar-bg"]).toBe("var(--muted)");
  expect(theme["color-avatar-text"]).toBe("var(--foreground)");
  expect(theme).not.toHaveProperty("color-avatar-selected-bg");
});

test("dark tabs use a valid transparent shadow in the shadow list", () => {
  expect(dark["control-shadow"]).toBe("0 0 #0000");
});

test("actions and blocked status keep their mock colors", () => {
  for (const [meaning, day, night] of [
    ["action-review-requested", "blue-700", "blue-300"],
    ["action-changes-requested", "yellow-900", "yellow-400"],
    ["action-replied", "purple-700", "purple-300"],
    ["action-approved", "green-700", "green-400"],
    ["status-blocked", "red-700", "red-400"],
  ]) {
    expect(light[meaning]).toBe(`var(--raw-${day})`);
    expect(dark[meaning]).toBe(`var(--raw-${night})`);
  }
  for (const [key, value] of Object.entries(theme)) {
    const match = key.match(/^color-action-badge-(.+)-text$/);
    if (match) expect(value, key).toBe(`var(--action-${match[1]})`);
  }
});

test("reduced motion disables animations and transitions", () => {
  expect(css).toContain("@media (prefers-reduced-motion: reduce)");
  const block = css.match(/@media \(prefers-reduced-motion: reduce\)\s*\{([\s\S]*?)^\}/m)?.[1];
  expect(block).toContain("animation: none;");
  expect(block).toContain("transition: none;");
  expect(
    Object.entries(theme)
      .filter(([name]) => name.startsWith("transition-duration-"))
      .map(([name, value]) => [value, reduced[name]]),
  ).toEqual([
    ["89ms", "0ms"],
    ["144ms", "0ms"],
  ]);
});

test("Tailwind generates every component and part utility and omits default scales and private colors", () => {
  const [block, normal] = compiler.candidatesToCss(["[&>div]:block!", "font-normal"]);
  expect(block).toContain("display: block !important");
  expect(normal).toContain("font-weight: var(--font-weight-normal)");
  const names = sourceCandidates(["tsx"]).filter(
    (name) => name.includes("-") && compiler.parseCandidate(name).length > 0,
  );
  expect(names).toContain("duration-fast");
  expect(names).toContain("animate-search");
  expect(names).toContain("animate-spin");
  expect(names.filter((name) => /(?:^|:)duration-\d/.test(name))).toEqual([]);
  const rules = compiler.candidatesToCss(names);
  expect(names.filter((_, index) => !rules[index])).toEqual([]);
  const removed = [
    "p-4",
    "p-0",
    "size-4",
    ...Object.keys(raw).map((name) => `bg-${name}`),
    "bg-red-500",
    "text-sm",
    "rounded-lg",
    "animate-pulse",
    "bg-primary",
    "text-foreground",
  ];
  expect(compiler.candidatesToCss(removed)).toEqual(removed.map(() => null));
});

test("every component color is used by a utility or by the theme", () => {
  const rules = compiler.candidatesToCss(sourceCandidates(["ts", "tsx", "css"])).join("\n");
  for (const key of Object.keys(theme)) {
    if (!key.startsWith("color-")) continue;
    const reference = `var(--${key})`;
    expect(rules.includes(reference) || css.includes(reference), key).toBe(true);
  }
});

type Color = { rgb: number[]; alpha: number };
function color(key: string, tokens: Record<string, string>): Color {
  const value = tokens[key];
  if (!value) throw new Error(`Unknown color ${key}`);
  if (value.startsWith("#")) {
    const hex = (value.length === 4 ? value.replace(/\w/g, "$&$&") : value).slice(1);
    return { rgb: [0, 2, 4].map((i) => Number.parseInt(hex.slice(i, i + 2), 16)), alpha: 1 };
  }
  if (value.startsWith("rgba(")) {
    const [r, g, b, alpha] = value.slice(5, -1).split(",").map(Number);
    return { rgb: [r, g, b], alpha };
  }
  const reference = value.match(/var\(--([\w-]+)\)/);
  if (!reference) throw new Error(value);
  const base = color(reference[1], tokens);
  const tint = value.match(/(\d+)%/);
  return tint ? { rgb: base.rgb, alpha: (base.alpha * Number(tint[1])) / 100 } : base;
}

function over(background: number[], { rgb, alpha }: Color) {
  return rgb.map((channel, i) => channel * alpha + background[i] * (1 - alpha));
}

function luminance(rgb: number[]) {
  const [r, g, b] = rgb
    .map((channel) => channel / 255)
    .map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

const panel = ["panel-bg"];
const solid = ["panel-solid-bg"];
const section = [...panel, "section-header-bg"];
const soft = [...panel, "row-soft-bg"];
const selected = [...panel, "row-selected-bg"];
function rowSurfaces(rows: string[][], extra: string[][] = []) {
  const text = [...rows, ...extra, ...rows.map((row) => [...row, "search-highlight-bg"])];
  return {
    "row-primary": text,
    "row-secondary": text,
    "action-badge-review-requested": rows,
    "action-badge-approved": rows,
    "action-badge-replied": rows,
    "action-badge-changes-requested": rows,
    "status-line-ready": rows,
    "status-line-blocked": rows,
    "status-line-detail": rows,
    "status-line-waiting": rows,
    avatar: rows.map((row) => [...row, "avatar-bg"]),
  };
}

const surfaces: Record<string, string[][]> = {
  ...rowSurfaces([panel, soft, selected], [solid, section]),
  input: [
    [...panel, "input-bg"],
    [...solid, "input-bg", "pattern-field-slot-bg"],
  ],
  "input-placeholder": [[...panel, "input-bg"]],
  tabs: [[...panel, "tabs-bg"]],
  "tabs-active": [[...panel, "tabs-bg", "tabs-active-bg"]],
  alert: [[...panel, "alert-bg"]],
  "alert-failure": [[...panel, "alert-failure-bg"]],
  failure: [solid, [...solid, "card-bg"], panel],
  success: [solid],
  select: [[...panel, "select-bg"], ["select-menu-bg"]],
  "select-label": [[...panel, "select-bg"], ["select-menu-bg"]],
  "select-item-active": [["select-menu-bg", "select-item-active-bg"]],
  button: [
    selected,
    [...panel, "button-bg"],
    [...panel, "button-hover-bg"],
    [...panel, "button-pressed-bg"],
    [...solid, "button-pressed-bg"],
  ],
  "button-ghost": [panel, solid],
  "button-primary": [[...panel, "button-primary-bg"]],
};

/** Contrast below 4.5:1 for each text color on its stacks of backgrounds, in both appearances. */
function contrastFailures(
  textSurfaces: Record<string, string[][]>,
  overrides: Record<string, string> = {},
) {
  const failures: Record<string, string> = {};
  for (const [mode, meanings] of Object.entries({ light, dark })) {
    const tokens = { ...raw, ...meanings, ...theme, ...overrides };
    const paint = (name: string) => color(`color-${name}`, tokens);
    for (const [text, backgrounds] of Object.entries(textSurfaces)) {
      for (const layers of backgrounds) {
        const surface = layers.map(paint).reduce(over, [0, 0, 0]);
        const a = luminance(surface);
        const b = luminance(over(surface, paint(`${text}-text`)));
        const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
        expect(Number.isFinite(ratio)).toBe(true);
        if (ratio < 4.5) failures[`${mode} ${text} ${layers.join(" ")}`] = ratio.toFixed(6);
      }
    }
  }
  return failures;
}

test("every component text color meets 4.5:1 on the default surfaces", () => {
  expect(
    Object.keys(theme)
      .filter((k) => k.endsWith("-text"))
      .sort(),
  ).toEqual(
    Object.keys(surfaces)
      .map((k) => `color-${k}-text`)
      .sort(),
  );
  expect(contrastFailures(surfaces)).toEqual({});
});

test("selection leaves row contents in their normal colors", () => {
  const candidates = sourceCandidates(["ts", "tsx"]);
  expect(candidates.filter((name) => name.startsWith("in-data-selected:"))).toEqual([]);
});

test("settings text meets 4.5:1 in both appearances", () => {
  const card = [...solid, "card-bg"];
  const gray = [...card, "row-selected-bg"];
  const pattern = [...card, "pattern-row-selected-bg"];
  const sidebar = [...solid, "row-soft-bg"];
  const search = [...solid, "input-bg"];
  const field = [...card, "input-bg"];
  const banner = [...solid, "alert-failure-bg"];
  const preview = [card, gray, [...card, "search-highlight-bg"], [...gray, "search-highlight-bg"]];
  const defaultButtons = [solid, card, banner];
  // Sidebar and pattern buttons use the default fill on hover.
  const buttonBases = [...defaultButtons, sidebar, pattern];
  expect(
    contrastFailures(
      {
        "row-primary": [solid, sidebar, [...sidebar, "row-selected-bg"], pattern, ...preview],
        "row-secondary": [solid, search, ...preview],
        avatar: [[...card, "avatar-bg"]],
        input: [search, field, [...field, "pattern-field-slot-bg"]],
        "input-placeholder": [search],
        failure: [solid, card],
        "alert-failure": [banner],
        success: [card],
        button: [
          ...buttonBases.map((base) => [...base, "button-bg"]),
          ...defaultButtons.map((base) => [...base, "button-hover-bg"]),
          ...buttonBases.map((base) => [...base, "button-pressed-bg"]),
        ],
        "button-primary": [[...card, "button-primary-bg"]],
        select: [[...card, "select-bg"], ["select-menu-bg"]],
        "select-item-active": [["select-menu-bg", "select-item-active-bg"]],
      },
      settings,
    ),
  ).toEqual({});
});
