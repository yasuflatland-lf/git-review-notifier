---
type: Engineering Standard
title: Issues and pull requests
description: How work is cut into issues, how issues and pull requests are numbered, and how dependencies between them are stated.
tags: [engineering, issues, pull-requests, planning]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-29T10:50:00Z" }
sources:
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
---

The app is built as a series of GitHub issues, each closed by one pull request. The user set the rules on this page.[^design-session] [Specification management](spec-management.md) covers the language rule, which applies to issues and pull requests too.

# One issue, one pull request

- An issue describes the work of exactly one pull request. Work that needs two pull requests is two issues.
- Issues are cut so that as many as possible can be worked on at the same time. Two issues that can run side by side touch different modules.
- An issue is precise enough that the builder never has to choose an interface or a module boundary. It names the types, the function and trait signatures, the files, and the documents that define the behavior. Everything below that level is the builder's choice.
- When structure has to change before a feature can be added, the change gets its own issue and comes before the feature. The cut follows the four layers, the value objects, functional cohesion, and the shared components described in [Layers](../architecture/layers.md).

# Numbering

A plan is a batch of N issues. Each title starts with the issue's place in the order, written `[k/N]`. A lower number never depends on a higher one, so working through the numbers in order is always valid.

The pull request that closes an issue starts its title with the same `[k/N]`. A later plan is a new batch with its own numbering.

# Dependencies

Each issue has a "Depends on" section that lists the issues that must be merged before work on it starts. It also names the issues it can run beside. An issue with no unmerged dependency can start at any time, whatever its number.

# What an issue contains

| Section | Content |
|---|---|
| Goal | What exists when the issue is closed, in one or two sentences |
| Specification | The documents that define the behavior |
| Scope | The files and modules to add, with type names and signatures |
| Rules | Constraints the builder must hold to |
| Out of scope | What belongs to another issue, with its number |
| Depends on | The issues to merge first, and the issues that can run beside this one |
| Done when | Checks that can be run |

# Pull requests

- The title is the issue title, `[k/N]` included.
- The description says which issue it closes.
- A pull request that pins down behavior the documents left open changes those documents in the same pull request.
- The check and build workflows in [CI](ci.md) must pass before a merge.

[^design-session]: User decisions from the design session
