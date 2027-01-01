---
type: Engineering Standard
title: CI
description: GitHub Actions runs checks, builds the app, manages releases and publishes the site.
tags: [engineering, ci, github-actions, build, release, codecov, sonarqube]
generated: { by: "codex/gpt-6", at: "2027-01-01T11:32:40Z" }
sources:
  - id: issue-543
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/543
    title: User decision to use GitHub OIDC for Codecov uploads
  - id: codecov-action
    resource: https://github.com/codecov/codecov-action/blob/84b928902c8a96b3233d9019a0c1384c2a593d32/action.yml
    title: Codecov action, OIDC and fork handling
  - id: sonar-coverage
    resource: Session with the user (2027-01-01)
    title: User decision to report coverage to SonarQube
  - id: sonar-project
    resource: https://sonarcloud.io/api/components/show?component=yasuflatland-lf_git-review-notifier
    title: SonarQube Cloud project key and organization for PR Nudger
  - id: sonar-lcov
    resource: https://docs.sonarsource.com/sonarqube-cloud/analyzing-source-code/test-coverage/test-coverage-parameters
    title: SonarQube Cloud documentation, Test coverage parameters
  - id: sonar-auth
    resource: https://github.com/SonarSource/sonarqube-auth-action/tree/v1.2.0
    title: SonarQube Cloud secretless analysis for GitHub Actions
  - id: issue-416
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/416
    title: "[45/50] Move the Rust presentation code that needs Tauri to its own crate"
  - id: issue-373
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/373
    title: Run the review-bell tool tests in pnpm test
  - id: issue-171
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/171
    title: Move the adapters that need Tauri to their own crate
  - id: issue-266
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/266
    title: Build both product pages and test them on pull requests
  - id: issue-288
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/288
    title: Show a 404 page for missing site addresses
  - id: issue-3
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/3
    title: Check workflow
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: build-triggers
    resource: Session with the user (2026-12-30)
    title: User decision on build triggers and OS-dependent inputs
  - id: build-exclusions
    resource: Session with the user (2026-12-30)
    title: User decision to skip the OS builds for check.yml and pages.yml changes
  - id: merge-checks
    resource: Session with the user (2026-12-30)
    title: User decision on required checks before a merge
  - id: code-quality-decision
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/86
    title: User decision of 2026-12-30 on code quality
  - id: sonar-automatic-analysis
    resource: https://docs.sonarsource.com/sonarqube-cloud/analyzing-source-code/automatic-analysis.md
    title: SonarQube Cloud documentation, Automatic analysis
  - id: sonar-project-gate
    resource: SonarQube Cloud API (2026-12-30)
    title: Project quality gate and conditions
  - id: sonar-quality-gates
    resource: https://docs.sonarsource.com/sonarqube-cloud/standards/managing-quality-gates/introduction-to-quality-gates.md
    title: SonarQube Cloud documentation, Introduction to quality gates
  - id: tauri-github-pipeline
    resource: https://v2.tauri.app/distribute/pipelines/github/
    title: Tauri v2, GitHub pipeline
  - id: issue-267
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/267
    title: Site publication and installer checks, issue #267
  - id: issue-333
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/333
    title: Publish the latest version file on the site
  - id: pages-api
    resource: GitHub REST API (2026-12-30)
    title: Pages site and environments of the repository
  - id: release-event
    resource: https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#release
    title: GitHub Docs, Release events
  - id: concurrency
    resource: https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency
    title: GitHub Docs, Control workflow concurrency
  - id: pages-workflow
    resource: https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages
    title: GitHub Docs, Using custom workflows with GitHub Pages
---

Builds run in GitHub Actions.[^design-session] [Toolchain](toolchain.md) lists the tools. The repository is public on GitHub, and the user installs the Renovate, Codecov, and SonarQube Cloud apps on it.[^design-session] [^code-quality-decision]

# Workflows

| Workflow | Trigger | What it does |
|---|---|---|
| Check | A pull request, or a push to the default branch | Formatting and linting, type checking, bundling the screens, tests, coverage for Codecov and SonarQube Cloud, and specification validation |
| Build | A pull request that changes an OS-dependent input, and once a week on the default branch[^build-triggers] | Builds the app for three operating systems and stores the artifacts |
| Release | A push of a tag that starts with `v`, or a manual dry run (designer's call) | Saves bundles for all four targets as workflow artifacts and attaches them to a draft release on tag pushes |
| Pages | A push to `main` that changes `site/**` or `.github/workflows/pages.yml`, a published release, or a manual run | Publishes both language pages with links to the latest stable installers[^issue-267] |

# Check

The check workflow runs on Linux.

| Job | Steps |
|---|---|
| TypeScript | Install dependencies, Biome check, Tailwind class check, [release notes](releases.md#release-notes) check, type check, bundle the screens with Vite, Vitest with coverage, the Node tests of the icon tools (`pnpm test:tools`)[^issue-373], save the LCOV report, then check the product pages[^issue-266] |
| Rust | Install the Linux libraries, check formatting with rustfmt, and run Clippy. Clear `src/ipc/generated/` and run `cargo test` with coverage. Fail if the TypeScript types regenerated by `cargo test` differ from the committed files. Save the LCOV report. |
| Codecov | After both test jobs pass, upload the TypeScript report with the `frontend` flag and the Rust report with the `rust` flag. Each upload runs independently and fails its job on error (designer's call). |
| SonarQube | After both test jobs pass, check out the full history, download both LCOV reports and scan the repository (designer's call). |
| Specification | Validate the OKF bundle with the [validator](spec-management.md#validation) downloaded at runtime from a pinned OKF commit and check the `AGENTS.md` line limit.[^issue-3] |

Only the Codecov and SonarQube jobs in Check have `id-token: write` (designer's call). On pushes to `main` and pull requests from this repository, Codecov authenticates uploads with GitHub OIDC.[^issue-543] On fork pull requests, the action uploads without a token.[^codecov-action]

The TypeScript job installs dependencies in `site/` with its frozen lockfile and runs Biome, type checks and Node tests. It builds both languages under `/pr-nudger/` with the committed release fixture. Playwright tests the build in headless Chromium and blocks requests outside the local preview.[^issue-266] It also opens missing addresses and checks the 404 page.[^issue-288] The job publishes no site.[^issue-266]

# Code quality

SonarQube Cloud checks code quality and imports coverage for TypeScript and Rust.[^code-quality-decision] [^sonar-coverage] The project key for PR Nudger is `yasuflatland-lf_git-review-notifier` in the `yasuflatland-lf` organization.[^sonar-project]

Under Administration > Analysis Method in SonarQube Cloud, turn off Automatic Analysis and enable secretless analysis for GitHub Actions.[^sonar-auth] Automatic Analysis cannot import coverage and blocks CI scans.[^sonar-automatic-analysis]

The authentication action exchanges the GitHub OIDC token for a short-lived project token and passes it to the scan step as `SONAR_TOKEN`.[^sonar-auth] The workflow needs no stored SonarQube secret. It skips the scan on fork pull requests (designer's call).

Both services read the same LCOV artifacts. The Rust job makes source paths relative to the repository so they resolve on other runners (designer's call). [Scanner settings](../../sonar-project.properties) point the TypeScript analyzer to `coverage/lcov.info` and the Rust analyzer to `src-tauri/lcov.info`.[^sonar-lcov]

The repository owner sets the source file exclusions in the SonarQube Cloud project under Administration > General Settings > Analysis Scope > Files.[^code-quality-decision] Tests are excluded because their repeated code would count as duplication. The settings must match this table.[^code-quality-decision]

| Exclusion | Reason |
|---|---|
| `docs/**` | Specification and the HTML prototype |
| `src/ipc/generated/**` | Types generated by ts-rs |
| `**/*.test.ts`, `**/*.test.tsx` | TypeScript tests |
| `**/tests.rs`, `**/*_tests.rs`, `**/tests/**` | Rust tests |
| `**/fixtures/**`, `src/testing/**`, `src-tauri/crates/application/src/testing/**` | Test data and test doubles |

The project uses the built-in Sonar way quality gate.[^sonar-project-gate] All conditions apply only to new code. SonarQube Cloud skips the coverage and duplication checks when there are fewer than 20 new lines.[^sonar-quality-gates]

| Measure | Requirement |
|---|---|
| Security, reliability, and maintainability ratings | A for each |
| Security hotspots reviewed | 100% |
| Coverage | At least 80% |
| Duplicated lines | At most 3% |

# Build

Builds use Tauri's official action with these targets.[^tauri-github-pipeline]

| Runner | Targets |
|---|---|
| macOS | Apple silicon and Intel |
| Ubuntu 22.04 | x86_64 |
| Windows | x86_64 |

On the Linux runner, the libraries Tauri needs are installed before the build. [Platform constraints](../architecture/platform-constraints.md) lists them.

Linux on Arm is not a target in the first version.

The build and release workflows pass the repository variable `OAUTH_CLIENT_ID` to the build as the environment variable `PR_NUDGER_OAUTH_CLIENT_ID`. The build succeeds even when the variable is empty. The client ID is public and stays out of the source code. [GitHub integration](../architecture/github-integration.md) explains how the app uses it.

On each pull request, the Detect changes job compares the merge commit with its first parent. It ignores `check.yml` and `pages.yml` at the exact paths below because the OS builds do not test either workflow.[^build-exclusions] It starts all four builds if any other changed file lies under a listed directory or matches a listed file path exactly.[^build-triggers] A move counts at both the old and new paths.

| Match | Path |
|---|---|
| Directory | `src-tauri/src/` |
| Directory | `src-tauri/crates/infrastructure/` |
| Directory | `src-tauri/crates/desktop/`[^issue-171] |
| Directory | `src-tauri/crates/shell/`[^issue-416] |
| Directory | `src-tauri/capabilities/` |
| Directory | `src-tauri/icons/` |
| Directory | `locales/` |
| Directory | `.github/` except `.github/workflows/check.yml` and `.github/workflows/pages.yml` |
| File | `src-tauri/Cargo.toml` |
| File | `src-tauri/Cargo.lock` |
| File | `src-tauri/.cargo/config.toml` |
| File | `src-tauri/tauri.conf.json` |
| File | `src-tauri/build.rs` |
| File | `package.json` |
| File | `pnpm-lock.yaml` |
| File | `rust-toolchain.toml` |

The infrastructure crate's build script compiles the catalogs in `locales/` into the app. The domain and application crates share the same code across operating systems, and the check workflow tests them.

A pull request with no OS-dependent changes relies on the check workflow. The Build result job succeeds when detection succeeds and either all four builds pass or the workflow skips them because none were needed.

The weekly run on the default branch always builds all four targets.[^build-triggers] It runs on Mondays at 03:23 UTC (designer's call). To build a chosen commit on demand, start a Release dry run.

# Release

On a tag push, the workflow stops if the tag has no [release notes](releases.md). Otherwise it creates a draft release named after the tag, with the notes above the pull request list GitHub generates, or reuses the existing draft for that tag without changing its text. A new push to the same tag cancels the previous push run if it is still in progress (designer's call).

The four builds have read-only access to the repository (designer's call). A separate job uploads bundles to the release only after all four builds succeed, so a failed build leaves the draft untouched (designer's call). Each macOS app ships as a `tar.gz` archive with the version and architecture in its name (designer's call).

The upload stops if the release is no longer a draft (designer's call). If a reused draft contains files this run did not build, the job stops and lists them (designer's call). Delete those files from the draft and re-run the failed job.

The user reviews the release before publishing it. The first version does no code signing or notarization. [Open questions](../product/open-questions.md) tracks that.

A manual run is always a dry run that builds all four targets and saves the bundles as workflow artifacts for inspection without creating or changing a release (designer's call).

# Pages

The Pages publishing source is GitHub Actions.[^issue-267] [^pages-api] The `github-pages` environment allows deployments from the `main` branch and from tags matching `v*` (designer's call).[^pages-api] A release event runs on the tag ref.[^release-event] Pages reports https://yasuflatland-lf.github.io/pr-nudger/ as the site URL and lists no custom domain.[^pages-api]

Pages skips drafts, prereleases and manual runs outside `main`.[^issue-267] Each of these runs gets its own concurrency group so it cannot replace a waiting run (designer's call). The `pages` group runs one workflow at a time through deployment.[^issue-267] A new run can replace the waiting run but cannot cancel the active run.[^concurrency]

The build job checks out current `main` even for a release event. It requests `releases/latest` with `contents: read`.[^issue-267] Its only other permission is `pages: read` (designer's call).

For a release event, the returned ID must match the event ID. The job skips publication if a newer stable release has replaced the event release. If the API lags, the job retries up to five times at 15-second intervals. An unresolved mismatch fails the job.[^issue-267] The job treats a higher stable version as newer and retries a 404 only for release events (designer's call). Other lookup errors fail the job.[^issue-267]

Installer filenames start with `git-review-notifier` through v0.7.0 and `pr-nudger` for later versions. The download URL must use the `yasuflatland-lf/pr-nudger` repository for every version (designer's call).

The job validates all four installers before saving the response to `$RUNNER_TEMP/release.json` (designer's call). The fetch, build and verification steps require an absolute path for `SITE_RELEASE_FILE`. The normalized path must lie under `site/`, the OS temporary directory or `RUNNER_TEMP` (if set) both before and after following symlinks. An allowed directory is ignored if its value is empty or relative, or if the directory does not exist (designer's call). The resolved path must end in `.json` (designer's call). All three steps reject dangling symlinks. For a new file, the fetch step resolves the parent directory before writing (designer's call).

The job installs dependencies with the frozen site lockfile (designer's call). It builds with `SITE_PUBLISH=1` and `SITE_RELEASE_FILE` pointing to the saved response.[^issue-267] It appends `/` to the base path from `configure-pages` for `SITE_BASE` (designer's call).

The build writes `latest.json` at the root of `site/dist` only when `SITE_RELEASE_FILE` points to a saved release response. It uses the same response as the installer links. For tag `v0.3.0`, the file contains `{"format":1,"version":"0.3.0"}` followed by one newline.[^issue-333]

Before uploading `site/dist`, the job checks that both HTML files link to exactly the four expected downloads.[^issue-267] It then checks that `latest.json` is a JSON object with exactly the keys `format` and `version`. `format` must be the number `1` and `version` must match the latest stable version from the saved response. A missing or invalid file stops deployment.[^issue-333]

The deploy job requires a successful build with `publish=true` (designer's call). Only this job gets `pages: write` and `id-token: write`. It deploys the artifact and reports the deployment URL in the `github-pages` environment.[^issue-267] [^pages-workflow]

# Merge requirements

The repository owner configures the `main` ruleset on GitHub to protect the default branch. It requires these GitHub Actions checks to pass before a merge.[^merge-checks]

| Workflow | Required check |
|---|---|
| Check | `typescript` |
| Check | `rust` |
| Check | `specification` |
| Build | `Build result` |

The ruleset excludes the four individual build jobs because the workflow skips them on pull requests with no OS-dependent changes. `Build result` runs on every pull request and fails if any needed build does not succeed.

The SonarQube Cloud check is not required for a merge (designer's call).

A branch must be up to date with the default branch before it can merge. The default branch cannot be deleted or force-pushed. Repository administrators can bypass the ruleset.

The ruleset matches a check by its reported job name. A pull request that adds, renames, or removes a listed job must update the table, and the owner must update the ruleset before that pull request merges (designer's call).

# Rules

- Merging into the default branch requires the check and build workflows to succeed. See [Merge requirements](#merge-requirements).
- Actions used in workflows and composite actions are pinned to a commit SHA, with the version in a comment (designer's call). Updates follow [Dependency updates](dependency-updates.md).
- A newer push to a pull request cancels that pull request's running check and build runs (designer's call).
- A newer push to the default branch does not cancel a run already in progress there (designer's call).
- Check and build runs cache Rust build output and downloaded dependencies to save time. The weekly build on the default branch renews the caches that pull request builds restore (designer's call).
- Release runs restore no cache, so nothing cached by another run reaches a released bundle (designer's call).
- Pages runs restore no cache (designer's call).

[^issue-3]: Check workflow, issue #3
[^issue-543]: Use GitHub OIDC for Codecov uploads, issue #543
[^codecov-action]: Codecov action, OIDC and fork handling
[^design-session]: User decisions from the design session
[^build-triggers]: User decision on build triggers and OS-dependent inputs
[^build-exclusions]: User decision to skip the OS builds for check.yml and pages.yml changes
[^merge-checks]: User decision on required checks before a merge
[^code-quality-decision]: User decision of 2026-12-30 on code quality
[^sonar-coverage]: User decision to report coverage to SonarQube, 2027-01-01
[^sonar-project]: SonarQube Cloud project key and organization for PR Nudger
[^sonar-lcov]: SonarQube Cloud documentation, Test coverage parameters
[^sonar-auth]: SonarQube Cloud secretless analysis for GitHub Actions
[^sonar-automatic-analysis]: SonarQube Cloud documentation, Automatic analysis
[^sonar-project-gate]: Project quality gate and conditions
[^sonar-quality-gates]: SonarQube Cloud documentation, Introduction to quality gates
[^tauri-github-pipeline]: Tauri v2, GitHub pipeline
[^issue-267]: Site publication and installer checks, issue #267
[^issue-333]: Publish the latest version file on the site, issue #333
[^pages-api]: Pages site and environments of the repository
[^release-event]: GitHub Docs, Release events
[^concurrency]: GitHub Docs, Control workflow concurrency
[^pages-workflow]: GitHub Docs, Using custom workflows with GitHub Pages
[^issue-266]: Build both product pages and test them on pull requests, issue #266
[^issue-288]: Show a 404 page for missing site addresses, issue #288
[^issue-171]: Move the adapters that need Tauri to their own crate, issue #171
[^issue-373]: Run the review-bell tool tests in pnpm test, issue #373
[^issue-416]: Move the Rust presentation code that needs Tauri to its own crate, issue #416
