import { readdirSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { __unstable__loadDesignSystem as loadDesignSystem } from "tailwindcss";
import { expect, test } from "vitest";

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
    for (const value of Object.values({ ...theme, ...meanings })) {
      for (const [, key] of value.matchAll(/var\(--([\w-]+)\)/g)) {
        expect({ ...theme, ...meanings, ...raw }, key).toHaveProperty(key);
      }
    }
  }
});

test("slot chips use review-requested blue at 16% in both appearances", () => {
  expect(theme["color-pattern-slot-bg"]).toBe("var(--slot)");
  for (const meanings of [light, dark]) {
    expect(meanings.slot).toBe(
      "color-mix(in srgb, var(--action-review-requested) 16%, transparent)",
    );
  }
});

test("reduced motion disables both timings", () => {
  expect(css).toContain("@media (prefers-reduced-motion: reduce)");
  expect(
    Object.entries(theme)
      .filter(([name]) => name.startsWith("transition-duration-"))
      .map(([name, value]) => [value, reduced[name]]),
  ).toEqual([
    ["89ms", "0ms"],
    ["144ms", "0ms"],
  ]);
});

test("Tailwind generates every component and part utility and omits default scales and private colors", async () => {
  const compiler = await loadDesignSystem(css, {
    loadStylesheet: async (id, base) => {
      const path =
        id === "tailwindcss" ? resolve("node_modules/tailwindcss/index.css") : resolve(base, id);
      return { path, base: dirname(path), content: read(path) };
    },
  });

  const classes = new Set<string>();
  for (const dir of ["src/components", "src/components/ui"]) {
    for (const file of readdirSync(dir).filter(
      (name) => name.endsWith(".tsx") && !name.endsWith(".test.tsx"),
    )) {
      // Parts keep utility lists in className attributes, cn calls and variant strings.
      const pattern = dir.endsWith("/ui")
        ? /(?:className=|cn\(\s*|cva\(\s*|(?<! ):\s*)"([^"\n]+)"/g
        : /className="([^"]+)"/g;
      for (const [, list] of read(`${dir}/${file}`).matchAll(pattern)) {
        if (list !== "default") for (const name of list.split(" ")) classes.add(name);
      }
    }
  }
  classes.add("bg-pattern-slot-bg");
  classes.add("bg-search-highlight-bg");
  const names = [...classes];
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

type Color = { rgb: number[]; alpha: number };
function color(key: string, tokens: Record<string, string>): Color {
  const value = tokens[key];
  if (!value) throw new Error(`Unknown color ${key}`);
  if (value.startsWith("#")) {
    const hex =
      value.length === 4
        ? value
            .slice(1)
            .split("")
            .map((c) => c + c)
            .join("")
        : value.slice(1);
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
const panel = "panel-bg";
const selected = "row-selected-bg";
const solid = "panel-solid-bg";
const surfaces: Record<string, string[]> = {
  "row-primary": [panel, solid, "section-header-bg", "row-soft-bg", "search-highlight-bg"],
  "row-secondary": [
    "heading-count-bg",
    panel,
    solid,
    "section-header-bg",
    "row-soft-bg",
    "search-highlight-bg",
  ],
  "row-faint": [panel, solid, "row-soft-bg", "search-highlight-bg"],
  "row-selected": [selected, "search-selected-highlight-bg"],
  "row-selected-secondary": [selected, "search-selected-highlight-bg", "status-line-selected-bg"],
  "action-badge-review-requested": [panel],
  "action-badge-approved": ["action-badge-approved-bg"],
  "action-badge-replied": ["action-badge-replied-bg"],
  "action-badge-changes-requested": ["action-badge-changes-requested-bg"],
  "action-badge-selected": [selected, "action-badge-selected-bg"],
  "action-badge-selected-changes-requested": ["action-badge-selected-changes-requested-bg"],
  "status-line-ready": ["status-line-ready-bg"],
  "status-line-blocked": ["status-line-blocked-bg"],
  "status-line-detail": ["status-line-blocked-bg", "status-line-ready-bg"],
  "status-line-waiting": [panel],
  "status-line-selected": ["status-line-selected-bg"],
  "sequence-tag": ["sequence-tag-bg"],
  input: ["input-bg"],
  "input-placeholder": ["input-bg"],
  tabs: ["tabs-bg"],
  "tabs-active": ["tabs-active-bg"],
  avatar: ["avatar-bg"],
  alert: ["alert-bg"],
  "alert-failure": ["alert-failure-bg"],
  select: ["select-bg", "select-menu-bg"],
  "select-label": ["select-bg", "select-menu-bg"],
  "select-item-active": ["select-item-active-bg"],
  button: ["button-bg", "button-hover-bg"],
  "button-ghost": [panel, solid],
  "button-primary": ["button-primary-bg"],
};

// Keep the approved colors until the designer supplies accessible replacements.
const mockContrastExceptions: Record<string, string> = {
  "light action-badge-selected action-badge-selected-bg": "3.96",
  "light status-line-selected status-line-selected-bg": "3.96",
  "light row-selected-secondary status-line-selected-bg": "3.35",
  "light row-selected search-selected-highlight-bg": "3.26",
  "light row-selected-secondary search-selected-highlight-bg": "2.83",
  "light row-faint search-highlight-bg": "4.00",
  "dark action-badge-selected action-badge-selected-bg": "3.96",
  "dark status-line-selected status-line-selected-bg": "3.96",
  "dark row-selected-secondary status-line-selected-bg": "3.35",
  "dark row-selected search-selected-highlight-bg": "3.26",
  "dark row-selected-secondary search-selected-highlight-bg": "2.83",
  "dark row-faint search-highlight-bg": "3.28",
  "dark row-secondary search-highlight-bg": "4.39",
};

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
  const failures: Record<string, string> = {};
  for (const [mode, meanings] of Object.entries({ light, dark })) {
    const tokens = { ...raw, ...meanings, ...theme };
    const paint = (name: string) => color(`color-${name}`, tokens);
    for (const [text, backgrounds] of Object.entries(surfaces)) {
      for (const bg of backgrounds) {
        const layers = [panel];
        if (bg.includes("selected-") && bg !== selected) layers.push(selected);
        if (bg === "tabs-active-bg") layers.push("tabs-bg");
        if (bg !== panel) layers.push(bg);
        const surface = layers.map(paint).reduce(over, paint("page-bg").rgb);
        const a = luminance(surface);
        const b = luminance(over(surface, paint(`${text}-text`)));
        const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
        expect(Number.isFinite(ratio)).toBe(true);
        if (ratio < 4.5) failures[[mode, text, bg].join(" ")] = ratio.toFixed(2);
      }
    }
  }
  expect(failures).toEqual(mockContrastExceptions);
});
