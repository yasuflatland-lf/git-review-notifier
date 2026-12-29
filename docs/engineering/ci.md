---
type: Engineering Standard
title: CI
description: The checks, the builds for three operating systems, and the release run in GitHub Actions.
tags: [engineering, ci, github-actions, build, release]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-29T15:09:23Z" }
sources:
  - id: issue-3
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/3
    title: Check workflow
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: tauri-github-pipeline
    resource: https://v2.tauri.app/distribute/pipelines/github/
    title: Tauri v2, GitHub pipeline
---

Builds run in GitHub Actions.[^design-session] [Toolchain](toolchain.md) lists the tools. The repository is public on GitHub, and the user installs the Renovate and Codecov apps on it.[^design-session] The work is split into three workflows, one per purpose.

# Workflows

| Workflow | Trigger | What it does |
|---|---|---|
| Check | A pull request, or a push to the default branch | Formatting and linting, type checking, tests, coverage measurement, upload to Codecov, and specification validation |
| Build | A pull request, or a push to the default branch | Builds the app for three operating systems and stores the artifacts |
| Release | A push of a tag that starts with `v` | Builds for three operating systems and attaches the artifacts to a draft GitHub Release |

# Check

The check workflow runs separate Linux jobs for TypeScript, Rust, and specification validation.

| Job | Steps |
|---|---|
| TypeScript | Install dependencies, Biome check, type check, Vitest with coverage, upload to Codecov with the flag `frontend` |
| Rust | Install the Linux libraries, run rustfmt and Clippy, clear `src/ipc/generated/`, run tests with coverage, then run doctests. Fail if the regenerated TypeScript types differ from the committed files. Upload coverage to Codecov with the flag `rust`. |
| Specification | Validate the OKF bundle with the [validator](spec-management.md#validation) downloaded at runtime from a pinned OKF commit and check the `AGENTS.md` line limit.[^issue-3] |

The upload steps run when the repository secret `CODECOV_TOKEN` is available.[^issue-3] They also run on pull requests from forks, which receive no repository secrets and upload without the token (designer's call).

# Build

Builds use Tauri's official action with these targets.[^tauri-github-pipeline]

| Runner | Targets |
|---|---|
| macOS | Apple silicon and Intel |
| Ubuntu 22.04 | x86_64 |
| Windows | x86_64 |

On the Linux runner, the libraries Tauri needs are installed before the build. [Platform constraints](../architecture/platform-constraints.md) lists them.

Linux on Arm is not a target in the first version.

# Release

A release is created as a draft, and the user reviews it before publishing. The first version does no code signing or notarization. [Open questions](../product/open-questions.md) tracks that.

The OAuth app's client ID reaches the build as an environment variable, held as a repository variable. It is not a secret, and it still stays out of the source code. [GitHub integration](../architecture/github-integration.md) explains how it is used.

# Rules

- Merging into the default branch requires the check and build workflows to succeed.
- Actions used in workflows are pinned to a version. Updates follow [Dependency updates](dependency-updates.md).
- Rust build output and downloaded dependencies are cached to shorten runs.

[^issue-3]: Check workflow, issue #3
[^design-session]: User decisions from the design session
[^tauri-github-pipeline]: Tauri v2, GitHub pipeline
