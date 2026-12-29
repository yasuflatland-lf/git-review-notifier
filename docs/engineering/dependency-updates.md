---
type: Engineering Standard
title: Dependency updates
description: The rules Renovate follows when it updates dependencies.
tags: [engineering, renovate, dependencies]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-29T12:00:00Z" }
sources:
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: renovate-options
    resource: https://docs.renovatebot.com/configuration-options/
    title: Renovate configuration options
  - id: release-age
    resource: https://docs.renovatebot.com/key-concepts/minimum-release-age/
    title: Renovate minimum release age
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
| Show pending approvals | Set `dependencyDashboard.enabled` to `true`. |
| Leave merging to the user | Omit `automerge`. It defaults to `false`. |
| Apply both rules to security fixes | Set `vulnerabilityAlerts.enabled` to `false` (designer's call). |

By default, Renovate skips both the age check and the approval requirement for security fix pull requests.[^renovate-options] Disabling those pull requests lets Renovate propose fixed versions as ordinary updates.

Renovate holds releases without a timestamp because `minimumReleaseAgeBehaviour` defaults to `"timestamp-required"`.[^renovate-options] The age check excludes transitive dependencies that the package manager adds to a lock file.[^release-age]

Minor and patch updates get a pull request without approval once they pass the three-day rule. Nothing merges automatically. The user merges a pull request after the check and build workflows in [CI](ci.md) succeed.

[^design-session]: User decisions from the design session
[^renovate-options]: [Renovate configuration options](https://docs.renovatebot.com/configuration-options/)
[^release-age]: [Renovate minimum release age](https://docs.renovatebot.com/key-concepts/minimum-release-age/), "What happens to transitive dependencies?"
