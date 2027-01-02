// @vitest-environment node
import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { compiler, sourceCandidates } from "../../scripts/check-classes";
import { contrastRatio, minimumContrast, over, type Paint, parsePaint, type Rgb } from "./contrast";
import { type DarkLevels, darkColors, lowestContrast } from "./darkAppearance";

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

function darkVariables(levels: DarkLevels) {
  return Object.fromEntries(
    Object.entries(darkColors(levels)).map(([name, value]) => [`dark-${name}`, value]),
  );
}

test("the dark defaults match the middle of both scales", () => {
  const defaults = Object.fromEntries(
    Object.entries(raw).filter(([name]) => name.startsWith("dark-")),
  );
  const expected = darkVariables({ background: 50, text: 50 });
  expect(Object.keys(defaults).sort()).toEqual(Object.keys(expected).sort());
  // The CSS formatter drops trailing zeros from opacity values.
  for (const [name, value] of Object.entries(expected)) {
    expect(parsePaint(defaults[name]), name).toEqual(parsePaint(value));
  }
});

test("only dark meanings read dark variables", () => {
  for (const tokens of [light, theme, settings]) {
    for (const value of Object.values(tokens)) expect(value).not.toContain("--dark-");
  }
});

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
    [dark, "#333437"],
  ] as const) {
    const surface = color("color-panel-bg", { ...raw, ...meanings, ...theme });
    expect(surface).toEqual(color("x", { x: value }));
  }
  expect(dark.surface).toBe("var(--dark-background)");
  expect(dark.background).toBe("var(--dark-background)");
  expect(css).not.toContain("backdrop-filter");
});

test("the settings window selects in gray and keeps each part's normal color", () => {
  expect(theme["color-pattern-row-selected-bg"]).toBe("var(--neutral-selected)");
  expect(light["neutral-selected"]).toBe("var(--raw-gray-200)");
  expect(dark["neutral-selected"]).toBe("var(--dark-neutral-selected)");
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

test("the body applies antialiased font smoothing on macOS", () => {
  const body = css.match(/body\s*\{([^}]+)\}/)?.[1];
  expect(body).toBeDefined();
  expect(body).toMatch(/@apply\s+(?:[^;]*\s)?antialiased(?=[\s;])/);
  const [rule] = compiler.candidatesToCss(["antialiased"]);
  expect(rule).toContain("-webkit-font-smoothing: antialiased");
});

test("11px row icons use a stroke width of 2.75 on the icon grid", () => {
  const [rule] = compiler.candidatesToCss(["stroke-badge-icon"]);
  expect(rule).toContain("stroke-width: 2.75;");
});

test("pressed buttons use the appearance-specific fill", () => {
  expect(theme["color-button-pressed-bg"]).toBe("var(--pressed)");
  expect(light.pressed).toBe("var(--raw-black-a16)");
  expect(dark.pressed).toBe("var(--dark-pressed)");
  expect(dark["settings-pressed"]).toBe(dark.pressed);
});

test("selection is a pale fill with a blue ring", () => {
  expect(dark.selected).toBe("var(--dark-selected)");
  const value = (key: string, meanings: Record<string, string>) =>
    color(key, { ...raw, ...meanings, ...theme });
  for (const [meanings, fill, ring] of [
    [light, "#dce6f6", "#0b5fd9"],
    [dark, "#224375", "#77adff"],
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

test("actions and blocked status use the colors for each appearance", () => {
  for (const [meaning, day, night] of [
    ["action-review-requested", "blue-700", "review-requested"],
    ["action-changes-requested", "yellow-900", "changes-requested"],
    ["action-replied", "purple-700", "replied"],
    ["action-approved", "green-700", "approved"],
    ["status-blocked", "red-700", "blocked"],
  ]) {
    expect(light[meaning]).toBe(`var(--raw-${day})`);
    expect(dark[meaning]).toBe(`var(--dark-${night})`);
  }
  for (const [key, value] of Object.entries(theme)) {
    const match = key.match(/^color-action-badge-(.+)-icon$/);
    if (match) expect(value, key).toBe(`var(--action-${match[1]})`);
  }
  expect(theme["color-progress-pie-merged"]).toBe("var(--action-approved)");
  expect(theme["color-progress-pie-reviewed"]).toBe("var(--action-review-requested)");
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

function color(key: string, tokens: Record<string, string>): Paint {
  const value = tokens[key];
  if (!value) throw new Error(`Unknown color ${key}`);
  const reference = value.match(/var\(--([\w-]+)\)/);
  if (!reference) return parsePaint(value);
  const base = color(reference[1], tokens);
  const tint = value.match(/(\d+)%/);
  return tint ? { rgb: base.rgb, alpha: (base.alpha * Number(tint[1])) / 100 } : base;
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
    "row-tertiary": rows,
    tag: text,
    "action-badge-review-requested-icon": rows,
    "action-badge-approved-icon": rows,
    "action-badge-replied-icon": rows,
    "action-badge-changes-requested-icon": rows,
    "progress-pie-merged": rows,
    "progress-pie-reviewed": rows,
    "status-line-ready-icon": rows,
    "status-line-blocked-icon": rows,
    "status-line-detail": rows,
    "status-line-waiting-icon": rows,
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
const settingsSurfaces: Record<string, string[][]> = {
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
};

function foregroundToken(name: string) {
  return name.endsWith("-icon") || name.startsWith("progress-pie-") ? name : `${name}-text`;
}

function contrastFailures(
  textSurfaces: Record<string, string[][]>,
  appearances: Record<string, Record<string, string>>,
  overrides: Record<string, string> = {},
) {
  const failures: Record<string, string> = {};
  for (const [mode, meanings] of Object.entries(appearances)) {
    const tokens = { ...raw, ...meanings, ...theme, ...overrides };
    const paint = (name: string) => color(`color-${name}`, tokens);
    for (const [text, backgrounds] of Object.entries(textSurfaces)) {
      for (const layers of backgrounds) {
        const surface = layers.map(paint).reduce<Rgb>(over, [0, 0, 0]);
        const ratio = contrastRatio(surface, over(surface, paint(foregroundToken(text))));
        expect(Number.isFinite(ratio)).toBe(true);
        if (ratio < minimumContrast) {
          failures[`${mode} ${text} ${layers.join(" ")}`] = ratio.toFixed(6);
        }
      }
    }
  }
  return failures;
}

test("every component text, icon and progress pie color meets 4.5:1 on the default surfaces", () => {
  expect(
    Object.keys(theme)
      .filter(
        (k) =>
          k.endsWith("-text") ||
          (k.startsWith("color-") && k.endsWith("-icon")) ||
          k.startsWith("color-progress-pie-"),
      )
      .sort(),
  ).toEqual(
    Object.keys(surfaces)
      .map((k) => `color-${foregroundToken(k)}`)
      .sort(),
  );
  expect(contrastFailures(surfaces, { light, dark })).toEqual({});
});

const [faded] = compiler.candidatesToCss(["row-faded"]);
// Only top-level closing braces start at the left margin.
const fadedBlocks = faded
  ?.trim()
  .split(/(?<=^\})\n/m)
  .map((part) => part.replace(/\s+/g, " "));

test("faded rows style only the two appearances and change only opacity in dark", () => {
  expect(fadedBlocks).toEqual([
    expect.stringMatching(/^@media \(prefers-color-scheme: light\) \{ \.row-faded \{/),
    "@media (prefers-color-scheme: dark) { .row-faded { opacity: 50%; } }",
  ]);
});

test("light faded rows use faint text and icons with 4.5:1 contrast on the panel", () => {
  const block = fadedBlocks?.[0] ?? "";
  const overrides = declarations(block);
  const names = [
    "row-primary",
    "row-secondary",
    "row-tertiary",
    "tag",
    "action-badge-review-requested-icon",
    "action-badge-approved-icon",
    "action-badge-replied-icon",
    "action-badge-changes-requested-icon",
    "status-line-ready-icon",
    "status-line-blocked-icon",
    "status-line-waiting-icon",
  ];
  for (const name of names) {
    expect(overrides[`color-${foregroundToken(name)}`], name).toBe("var(--text-faint)");
  }
  expect(block).toContain("color: var(--color-row-primary-text);");
  expect(overrides["font-weight-medium"]).toBe("var(--font-weight-normal)");
  const backgrounds = Object.fromEntries(names.map((name) => [name, [panel]]));
  expect(contrastFailures(backgrounds, { light }, overrides)).toEqual({});
});

test("selection leaves row contents in their normal colors", () => {
  const candidates = sourceCandidates(["ts", "tsx"]);
  expect(candidates.filter((name) => name.startsWith("in-data-selected:"))).toEqual([]);
});

test("settings text meets 4.5:1 in both appearances", () => {
  expect(contrastFailures(settingsSurfaces, { light, dark }, settings)).toEqual({});
});

test("the lowest ratio predicts failures across both windows", () => {
  for (let background = 0; background <= 100; background += 10) {
    for (let text = 0; text <= 100; text += 10) {
      const levels = { background, text };
      const appearances = { dark: { ...dark, ...darkVariables(levels) } };
      const failures = {
        ...contrastFailures(surfaces, appearances),
        ...contrastFailures(settingsSurfaces, appearances, settings),
      };
      expect(Object.keys(failures).length > 0, JSON.stringify(levels)).toBe(
        lowestContrast(levels) < minimumContrast,
      );
    }
  }
});
