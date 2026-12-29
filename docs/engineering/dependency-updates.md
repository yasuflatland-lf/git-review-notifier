---
type: Engineering Standard
title: Dependency updates
description: The rules Renovate follows when it updates dependencies.
tags: [engineering, renovate, dependencies]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-29T07:39:33Z" }
sources:
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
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

# What the configuration must achieve

Write the configuration file to meet the intents below. The option names have not been checked against Renovate's documentation, so the builder confirms them. [Open questions](../product/open-questions.md) tracks this.

| Intent | Direction |
|---|---|
| Only versions three or more days old | Set the minimum release age to 3 days. |
| No pull request for a version younger than three days | Configure Renovate to create neither a branch nor a pull request until the age check passes. |
| Major updates need approval | For updates of type major only, require approval in the Dependency Dashboard. |
| Pending approvals are visible | Enable the Dependency Dashboard. |

Minor and patch updates get a pull request without approval once they pass the three-day rule. Nothing merges automatically. The user merges a pull request after the check and build workflows in [CI](ci.md) succeed.

[^design-session]: User decisions from the design session
