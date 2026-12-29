---
type: Engineering Standard
title: CI
description: The checks, the builds for three operating systems, and the release run in GitHub Actions.
tags: [engineering, ci, github-actions, build, release]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-29T17:23:14Z" }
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
| Release | A push of a tag that starts with `v`, or a manual dry run (designer's call) | Saves bundles for all four targets as workflow artifacts and attaches them to a draft release on tag pushes |

# Check

The check workflow runs separate Linux jobs for TypeScript, Rust, and specification validation.

| Job | Steps |
|---|---|
| TypeScript | Install dependencies, Biome check, type check, Vitest with coverage, upload to Codecov with the flag `frontend` |
| Rust | Install the Linux libraries, rustfmt check, clippy, cargo test with coverage, doctests, upload to Codecov with the flag `rust`. The job fails if the TypeScript types in `src/ipc/generated/` differ from what `cargo test` writes. |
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

The build and release workflows pass the repository variable `OAUTH_CLIENT_ID` to the build as the environment variable `GRN_OAUTH_CLIENT_ID`. The build succeeds even when the variable is empty. The client ID is public and stays out of the source code. [GitHub integration](../architecture/github-integration.md) explains how the app uses it.

# Release

On a tag push, the workflow creates a draft release named after the tag or reuses the existing draft for that tag. A new push to the same tag cancels the previous push run if it is still in progress (designer's call).

The four builds have read-only access to the repository (designer's call). A separate job uploads bundles to the release only after all four builds succeed, so a failed build leaves the draft untouched (designer's call). Each macOS app ships as a `tar.gz` archive with the version and architecture in its name (designer's call).

The upload stops if the release is no longer a draft (designer's call). If a reused draft contains files this run did not build, the job stops and lists them (designer's call). Delete those files from the draft and re-run the failed job.

The user reviews the release before publishing it. The first version does no code signing or notarization. [Open questions](../product/open-questions.md) tracks that.

A manual run is always a dry run that builds all four targets and saves the bundles as workflow artifacts for inspection without creating or changing a release (designer's call).

# Rules

- Merging into the default branch requires the check and build workflows to succeed.
- Actions used in workflows and composite actions are pinned to a commit SHA, with the version in a comment (designer's call). Updates follow [Dependency updates](dependency-updates.md).
- Check and build runs cache Rust build output and downloaded dependencies to save time.
- Release runs restore no cache, so nothing cached by another run reaches a released bundle (designer's call).

[^issue-3]: Check workflow, issue #3
[^design-session]: User decisions from the design session
[^tauri-github-pipeline]: Tauri v2, GitHub pipeline
