---
type: Engineering Standard
title: Toolchain
description: The languages, frameworks, lint and test tools, and how coverage is measured.
tags: [engineering, tauri, rust, typescript, tailwind, shadcn, biome, vitest, codecov, sonarqube]
generated: { by: "codex/gpt-6", at: "2027-01-01T11:12:40Z" }
sources:
  - id: sonar-coverage
    resource: Session with the user (2027-01-01)
    title: User decision to report coverage to SonarQube
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: code-quality-decision
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/86
    title: User decision of 2026-12-30 on code quality
  - id: npm-registry
    resource: https://www.npmjs.com/
    title: npm registry, package versions read on 2026-12-29
---

This document lists the tools used to build the app. [Layers](../architecture/layers.md) covers how the code is divided, and [CI](ci.md) covers how the tools run in automation.

# Tools the user chose

The user specified these.[^design-session] [^code-quality-decision] [^sonar-coverage]

| Purpose | Tool |
|---|---|
| Desktop app framework | Tauri with Rust |
| Screen language | TypeScript |
| Styling | Tailwind CSS, latest version |
| Component library | shadcn/ui |
| TypeScript formatting and linting | Biome |
| TypeScript tests | Vitest |
| Builds | GitHub Actions |
| Dependency updates | Renovate |
| Coverage reporting | Codecov and SonarQube Cloud |
| Code quality and quality gate | SonarQube Cloud |

On 2026-12-29 the npm registry listed `tailwindcss` 4.3.5 and the `shadcn` command line tool 4.24.1.[^npm-registry] The project starts on the newest versions published when it is scaffolded, and Renovate keeps them current under the rules in [Dependency updates](dependency-updates.md). [Shared components](../ui/components.md) says how the two are used.

# Tools the designer chose

The designer proposed these and the user approved them.[^design-session]

| Purpose | Tool | Reason |
|---|---|---|
| Tauri version | v2 | [Platform constraints](../architecture/platform-constraints.md) was checked against the v2 documentation. |
| Screen library | React | shadcn/ui is a React library, so the user's choice of shadcn/ui settles this. |
| Tailwind build | `@tailwindcss/vite` | It runs inside the Vite build that Tauri already uses. |
| Icons | The icon set shadcn/ui installs | One set for every screen |
| Screen build | Vite | The default pairing for Tauri and Vitest |
| Rust formatting and linting | rustfmt, clippy | Standard for Rust |
| Rust tests | cargo test | Standard for Rust |
| Rust coverage | cargo-llvm-cov | Writes LCOV reports for both services |
| TypeScript coverage | Vitest's coverage support | Needs no extra tool |

# Build tools and libraries

| Purpose | Choice |
|---|---|
| Package manager | pnpm |
| Type generation from Rust to TypeScript | `ts-rs` is a development dependency. It generates the TypeScript types when the tests run. |
| OS credential store | The `keyring` crate |
| Message catalog reader | Two small readers written in this repository, one in TypeScript and one in Rust. TypeScript uses `Intl.PluralRules` and Rust uses the `intl_pluralrules` crate to select the plural category. |
| HTTP client | `reqwest` |
| Logging | `tracing` |
| Property tests in Rust | `proptest`, a development dependency of every Rust crate in the workspace (designer's call) |
| Property tests in TypeScript | `fast-check` |

# What passes

| Subject | Criterion |
|---|---|
| TypeScript | No Biome lint or format violations. Type checking succeeds. |
| Rust | rustfmt reports no diff. clippy reports no warnings. |
| Tests | All pass. |

# Where tests go

Each layer is tested in its own way, as listed under "Tests per layer" in [Layers](../architecture/layers.md).

Domain example tests mirror the tables in the rule documents. A change to a rule updates the document table and the test table in the same change.

In every layer, put property tests beside the example tests for the same code. When a property finds a failing case, add it as a row in the example table. Run every property with file persistence off and never commit a regression file (designer's call). A property test returns or awaits `fc.assert`, because it reports a counterexample through the promise it returns.

# Coverage

Vitest and cargo-llvm-cov each write an LCOV report. Codecov tracks the two trends separately with the `frontend` and `rust` flags.[^code-quality-decision] [SonarQube Cloud](ci.md#code-quality) imports both reports in one scan and evaluates the quality gate.[^sonar-coverage]

The first version uses Codecov's default threshold, which fails a change that lowers coverage. The user sets a fixed target once real numbers exist.

The domain layer has no input or output, so tests cover every branch of every rule. OS-dependent infrastructure code (notifications, the tray icon, the credential store) may be left out of automated tests. Code left out is excluded in the Codecov configuration, with the reason written next to it.

[^design-session]: User decisions from the design session
[^code-quality-decision]: User decision of 2026-12-30 on code quality
[^sonar-coverage]: User decision to report coverage to SonarQube, 2027-01-01
[^npm-registry]: npm registry, package versions read on 2026-12-29
