---
type: Engineering Standard
title: Dependency updates
description: The rules Renovate follows when it updates dependencies.
tags: [engineering, renovate, dependencies]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-30T11:03:20Z" }
sources:
  - id: issue-266
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/266
    title: Build both product pages and test them on pull requests
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: renovate-options
    resource: https://docs.renovatebot.com/configuration-options/
    title: Renovate configuration options
  - id: release-age
    resource: https://docs.renovatebot.com/key-concepts/minimum-release-age/
    title: Renovate minimum release age
  - id: renovate-source
    resource: https://github.com/renovatebot/renovate/tree/45.53.0/lib
    title: Renovate 45.53.0 source
---

Renovate updates the dependencies.[^design-session] [Toolchain](toolchain.md) lists the other tools.

# Rules

The user set two rules.[^design-session]

| Rule | Detail |
|---|---|
| Only versions released three or more days ago | A version that was just published is not a candidate. The delay gives a bad release time to be withdrawn. |
| Major updates need approval | Renovate opens no pull request for a major update until the user approves it. |

# What is covered

| Dependencies | Managed in |
|---|---|
| TypeScript side | `package.json` |
| Product pages | `site/package.json`[^issue-266] |
| Rust side | `Cargo.toml` |
| GitHub Actions | The workflow files |

shadcn/ui parts are source files copied into the repository, so Renovate does not update them. Renovate updates the packages those files import. A part is refreshed by running the shadcn command line tool again, in a pull request of its own.

# Renovate configuration

[`renovate.json`](../../renovate.json) at the repository root holds the configuration.[^renovate-options]

| Intent | Setting |
|---|---|
| Wait three days after release | Set `minimumReleaseAge` to `"3 days"`. |
| Create no branch or pull request until the age check passes | Set `internalChecksFilter` to `"strict"`. |
| Require approval for major updates | In `packageRules`, set `matchUpdateTypes` to `["major"]` and `dependencyDashboardApproval` to `true`. |
| Pin site dependencies to exact versions | Set `rangeStrategy` to `"pin"` for the npm manager in `site/package.json`.[^issue-266] |
| Show pending approvals | Set `dependencyDashboard.enabled` to `true`. |
| Leave merging to the user | Omit `automerge`. It defaults to `false`. |
| Apply both rules to security fixes | Set `vulnerabilityAlerts.enabled` to `false` (designer's call). |
| Update packages released from one repository together | Set `extends` to `["group:monorepos"]` (designer's call). |
| Keep Cargo from locking a newer release | Set `cargo.minimumReleaseAgePackageManagerSync` to `true`. Renovate marks this option experimental (designer's call). |

By default, Renovate skips both the age check and the approval requirement for security fix pull requests.[^renovate-options] With those pull requests disabled, a fixed version of a direct dependency arrives as an ordinary update. Renovate proposes no fix for a package that appears only in a lock file.[^renovate-source] [Open questions](../product/open-questions.md) records this gap.

Renovate holds releases without a timestamp because `minimumReleaseAgeBehaviour` defaults to `"timestamp-required"`.[^renovate-options] Renovate's age check excludes transitive dependencies that the package manager adds to a lock file.[^release-age] When Renovate updates `Cargo.lock`, it also passes the age to Cargo, which applies it to the transitive crates it resolves.[^renovate-source]

For a GitHub Action, Renovate dates a version from its tag, or from its GitHub Release when that is later. A lightweight tag takes the date of its commit, so a tag with no Release that points to an older commit can pass the check on the day it is created.[^renovate-source]

Ticking an update under Pending Status Checks in the Dependency Dashboard creates its pull request before the three days have passed.[^renovate-source] For a crate, Cargo still applies the age, so the `Cargo.lock` update in that pull request does not take the newer release. Retry it from the pull request once the release is three days old.

Minor and patch updates get a pull request without approval once they pass the three-day rule. Nothing merges automatically. The user merges a pull request after the check and build workflows in [CI](ci.md) succeed.

[^design-session]: User decisions from the design session
[^renovate-options]: Renovate configuration options
[^release-age]: Renovate minimum release age, "What happens to transitive dependencies?"
[^renovate-source]: Renovate 45.53.0 source
[^issue-266]: Build both product pages and test them on pull requests, issue #266
