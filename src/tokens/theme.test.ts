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

test("the settings window selects in gray and keeps each part's normal color", () => {
  expect(light["neutral-selected"]).toBe("var(--raw-gray-200)");
  expect(dark["neutral-selected"]).toBe("var(--raw-gray-700)");
  expect(settings).toEqual({
    "color-card-bg": "var(--card)",
    "color-row-selected-bg": "var(--neutral-selected)",
    "color-row-selected-text": "var(--foreground)",
    "color-row-selected-secondary-text": "var(--text-secondary)",
    "color-row-selection-ring": "var(--separator)",
    "color-search-selected-highlight-bg": "var(--search-highlight)",
    "color-avatar-selected-bg": "var(--muted)",
    "color-count-pill-selected-bg": "var(--muted)",
    "color-count-pill-selected-text": "var(--text-secondary)",
    "color-count-pill-selected-ring": "transparent",
    "color-sequence-tag-selected-bg": "var(--muted)",
    "color-sequence-tag-selected-text": "var(--text-secondary)",
    "color-sequence-tag-selected-ring": "transparent",
    "color-action-badge-selected-bg": "var(--muted)",
    "color-action-badge-selected-text": "var(--foreground)",
    "color-action-badge-selected-ring": "var(--separator)",
    "color-action-badge-selected-changes-requested-bg": "var(--action-changes-requested-fill)",
    "color-action-badge-selected-changes-requested-text": "var(--action-changes-requested)",
    "color-action-badge-selected-changes-requested-ring": "var(--action-changes-requested-ring)",
    "color-status-line-selected-bg": "var(--muted)",
    "color-status-line-selected-text": "var(--foreground)",
    "color-status-line-selected-ring": "var(--separator)",
  });
});

test("cards are white only in the light settings window", () => {
  expect(theme["color-card-bg"]).toBe("var(--hover)");
  expect(light.card).toBe("var(--raw-white)");
  expect(dark.card).toBe("var(--raw-white-a06)");
});

test("an open list keeps the accent highlight", () => {
  expect(theme["color-select-item-active-bg"]).toBe("var(--selected)");
  expect(settings).not.toHaveProperty("selected");
});

test("the body leaves the desktop visible through translucent surfaces", () => {
  const body = css.match(/body\s*\{([^}]+)\}/)?.[1];
  expect(body).toBeDefined();
  expect(body).not.toMatch(/bg-|background/);
});

test("pressed buttons use the appearance-specific fill", () => {
  expect(theme["color-button-pressed-bg"]).toBe("var(--pressed)");
  expect(light.pressed).toBe("var(--raw-black-a16)");
  expect(dark.pressed).toBe("var(--raw-white-a30)");
});

test("the selected avatar mixes white into an opaque selection fill", () => {
  expect(theme["color-avatar-selected-bg"]).toBe(
    "color-mix(in srgb, var(--on-selected) 12%, var(--selected))",
  );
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
    const match = key.match(/^color-action-badge-(?!selected-)(.+)-(text|bg|ring)$/);
    if (!match) continue;
    const [, action, part] = match;
    const suffix = part === "text" ? "" : part === "bg" ? "-fill" : "-ring";
    expect(value, key).toBe(`var(--action-${action}${suffix})`);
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
  const [block, normal, blur] = compiler.candidatesToCss([
    "[&>div]:block!",
    "font-normal",
    "backdrop-blur-21",
  ]);
  expect(theme["blur-21"]).toBe("var(--spacing-21)");
  expect(blur).toContain("blur(var(--blur-21))");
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

// Each stack starts on the mock's opaque page, underneath the translucent panel.
const panel = ["panel-bg"];
const solid = ["panel-solid-bg"];
const section = [...panel, "section-header-bg"];
const soft = [...panel, "row-soft-bg"];
const selected = [...panel, "row-selected-bg"];
const card = [...solid, "row-soft-bg"];
const pattern = [...card, "pattern-row-selected-bg"];
const onRows = (fill: string) => [
  [...panel, fill],
  [...soft, fill],
];
const row = [panel, solid, soft, ...onRows("search-highlight-bg")];
const surfaces: Record<string, string[][]> = {
  "row-primary": [...row, section, pattern],
  "row-secondary": [...row, section],
  "row-faint": row,
  "row-selected": [
    selected,
    [...selected, "search-selected-highlight-bg"],
    [...selected, "avatar-selected-bg"],
  ],
  "row-selected-secondary": [
    selected,
    [...selected, "search-selected-highlight-bg"],
    [...selected, "status-line-selected-bg"],
  ],
  "action-badge-review-requested": [panel, soft],
  "action-badge-approved": onRows("action-badge-approved-bg"),
  "action-badge-replied": onRows("action-badge-replied-bg"),
  "action-badge-changes-requested": onRows("action-badge-changes-requested-bg"),
  "action-badge-selected": [selected, [...selected, "action-badge-selected-bg"]],
  "action-badge-selected-changes-requested": [
    [...selected, "action-badge-selected-changes-requested-bg"],
  ],
  "status-line-ready": onRows("status-line-ready-bg"),
  "status-line-blocked": onRows("status-line-blocked-bg"),
  "status-line-detail": [...onRows("status-line-blocked-bg"), ...onRows("status-line-ready-bg")],
  "status-line-waiting": [panel, soft],
  "status-line-selected": [[...selected, "status-line-selected-bg"]],
  "sequence-tag": onRows("sequence-tag-bg"),
  "sequence-tag-selected": [[...selected, "sequence-tag-selected-bg"]],
  "count-pill": [
    [...panel, "count-pill-bg"],
    [...section, "count-pill-bg"],
  ],
  "count-pill-selected": [[...selected, "count-pill-selected-bg"]],
  input: [
    [...panel, "input-bg"],
    [...solid, "input-bg", "pattern-field-slot-bg"],
  ],
  "input-placeholder": [[...panel, "input-bg"]],
  tabs: [[...panel, "tabs-bg"]],
  "tabs-active": [[...panel, "tabs-bg", "tabs-active-bg"]],
  avatar: [[...panel, "avatar-bg"]],
  alert: [[...panel, "alert-bg"]],
  "alert-failure": [[...panel, "alert-failure-bg"]],
  failure: [solid, card, panel],
  success: [solid],
  select: [[...panel, "select-bg"], ["select-menu-bg"]],
  "select-label": [[...panel, "select-bg"], ["select-menu-bg"]],
  "select-item-active": [["select-menu-bg", "select-item-active-bg"]],
  button: [
    [...panel, "button-bg"],
    [...panel, "button-hover-bg"],
    [...panel, "button-pressed-bg"],
    [...solid, "button-pressed-bg"],
  ],
  "button-ghost": [panel, solid],
  "button-primary": [[...panel, "button-primary-bg"]],
};

// Keep the approved colors until the designer supplies accessible replacements.
const mockContrastExceptions: Record<string, string> = {
  "light row-faint panel-bg search-highlight-bg": "4.00",
  "light row-faint panel-bg row-soft-bg search-highlight-bg": "3.88",
  "light row-selected panel-bg row-selected-bg search-selected-highlight-bg": "3.26",
  "light row-selected-secondary panel-bg row-selected-bg search-selected-highlight-bg": "2.83",
  "light row-selected-secondary panel-bg row-selected-bg status-line-selected-bg": "3.35",
  "light action-badge-approved panel-bg row-soft-bg action-badge-approved-bg": "4.19",
  "light action-badge-selected panel-bg row-selected-bg action-badge-selected-bg": "3.96",
  "light status-line-ready panel-bg row-soft-bg status-line-ready-bg": "4.37",
  "light status-line-selected panel-bg row-selected-bg status-line-selected-bg": "3.96",
  "light sequence-tag-selected panel-bg row-selected-bg sequence-tag-selected-bg": "3.96",
  "light count-pill-selected panel-bg row-selected-bg count-pill-selected-bg": "3.96",
  "dark row-secondary panel-bg search-highlight-bg": "4.39",
  "dark row-secondary panel-bg row-soft-bg search-highlight-bg": "3.94",
  "dark row-faint panel-bg search-highlight-bg": "3.28",
  "dark row-faint panel-bg row-soft-bg search-highlight-bg": "3.00",
  "dark row-selected panel-bg row-selected-bg search-selected-highlight-bg": "3.26",
  "dark row-selected-secondary panel-bg row-selected-bg search-selected-highlight-bg": "2.83",
  "dark row-selected-secondary panel-bg row-selected-bg status-line-selected-bg": "3.35",
  "dark action-badge-selected panel-bg row-selected-bg action-badge-selected-bg": "3.96",
  "dark status-line-selected panel-bg row-selected-bg status-line-selected-bg": "3.96",
  "dark sequence-tag-selected panel-bg row-selected-bg sequence-tag-selected-bg": "3.96",
  "dark count-pill-selected panel-bg row-selected-bg count-pill-selected-bg": "3.96",
};

/** Contrast below 4.5:1 for each text color on its stacks of backgrounds, in both appearances. */
function contrastFailures(
  textSurfaces: Record<string, string[][]>,
  overrides: Record<string, string> = {},
) {
  const desktop = { light: "#e9ebee", dark: "#0b0d0f" };
  const failures: Record<string, string> = {};
  for (const [mode, meanings] of Object.entries({ light, dark })) {
    const tokens = { ...raw, ...meanings, ...theme, ...overrides };
    const page = color(mode, desktop).rgb;
    const paint = (name: string) => color(`color-${name}`, tokens);
    for (const [text, backgrounds] of Object.entries(textSurfaces)) {
      for (const layers of backgrounds) {
        const surface = layers.map(paint).reduce(over, page);
        const a = luminance(surface);
        const b = luminance(over(surface, paint(`${text}-text`)));
        const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
        expect(Number.isFinite(ratio)).toBe(true);
        if (ratio < 4.5) failures[`${mode} ${text} ${layers.join(" ")}`] = ratio.toFixed(2);
      }
    }
  }
  return failures;
}

test("every component text color meets 4.5:1 or matches a measured mock exception", () => {
  expect(
    Object.keys(theme)
      .filter((k) => k.endsWith("-text"))
      .sort(),
  ).toEqual(
    Object.keys(surfaces)
      .map((k) => `color-${k}-text`)
      .sort(),
  );
  expect(contrastFailures(surfaces)).toEqual(mockContrastExceptions);
});

test("text on a gray row in the settings window meets 4.5:1 or is a pair it never draws", () => {
  const gray = Object.fromEntries(
    Object.entries(surfaces)
      .filter(([text]) => text.includes("selected"))
      .map(([text, stacks]) => [
        text,
        stacks.map((stack) => ["panel-solid-bg", "card-bg", ...stack.slice(1)]),
      ]),
  );
  // Only panel search marks a reference line, so this pair is never drawn in settings.
  expect(contrastFailures(gray, settings)).toEqual({
    "dark row-selected-secondary panel-solid-bg card-bg row-selected-bg search-selected-highlight-bg":
      "3.44",
  });
});
