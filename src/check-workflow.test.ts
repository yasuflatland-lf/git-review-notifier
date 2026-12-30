// @vitest-environment node
import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { overrides } from "../biome.json";
import { scripts } from "../package.json";

const workflow = readFileSync(".github/workflows/check.yml", "utf8");
const rust = workflow.split("\n  rust:\n")[1].split("\n\n")[0];

test("pnpm check fails on Biome warnings and checks Tailwind classes and release notes", () => {
  expect(scripts.check).toBe(
    "biome check --error-on-warnings . && node scripts/check-classes.ts && node scripts/check-release-notes.ts",
  );
});

test("features must import shared components instead of UI parts", () => {
  const features = overrides.find(({ includes }) => includes.includes("src/features/**"));
  const rule = features?.linter.rules.style.noRestrictedImports;
  expect(rule?.level).toBe("error");
  expect(rule?.options.patterns.flatMap(({ group }) => group)).toEqual(
    expect.arrayContaining(["**/components/ui", "**/components/ui/**"]),
  );
});

test("Clippy, coverage and doctests use the committed lockfile", () => {
  for (const command of ["clippy", "llvm-cov", "test --workspace --doc"]) {
    expect(rust).toMatch(new RegExp(`- run: cargo ${command} .*--locked(?: |$)`, "m"));
  }
});

test("the Rust job runs doctests immediately after coverage", () => {
  expect(rust).toMatch(
    /- run: cargo llvm-cov .*\n +- run: cargo test --workspace --doc --locked$/m,
  );
});

test("both Codecov uploads run with a token or on pull requests from forks", () => {
  const condition =
    "env.HAS_CODECOV_TOKEN == 'true' || (github.event_name == 'pull_request' && " +
    "github.event.pull_request.head.repo.full_name != github.repository)";
  const uploads = workflow.split("- uses: codecov/codecov-action@").slice(1);
  expect(uploads).toHaveLength(2);
  for (const step of uploads) {
    expect(step.split("\n")[1].trim()).toBe(`if: ${condition}`);
  }
});
