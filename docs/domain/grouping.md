---
type: Domain Rule
title: Grouping
description: Rules that group pull requests by a title pattern and order them by sequence number.
tags: [domain, grouping, pattern]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-29T07:39:33Z" }
sources:
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
---

Grouping shows related pull requests together, using text in the title such as `PLA-482 2/3`. Title formats change over time, so the viewer can register several patterns.[^design-session] [Settings](../ui/settings.md) defines the screen.

# Fill-in templates

The first version uses fill-in templates.[^design-session] The viewer writes a sample title and replaces the parts that vary with these three slots.

| Slot | Matches | Role |
|---|---|---|
| `{id}` | One or more digits | The end of the group key |
| `{n}` | One or more digits | The position in the sequence |
| `{total}` | One or more digits | The length of the sequence |

Every other character matches itself. Matching is case-sensitive. One space in the template matches one or more whitespace characters in the title. The template may match anywhere in the title.

The group key is the text matched from the start of the template through `{id}`. For example, the template `PLA-{id} {n}/{total}` applied to the title `PLA-482 2/3 Add retry policy type` gives the group key `PLA-482`, position 2, and length 3.

# Examples

| Template | Title | Group key | Sequence |
|---|---|---|---|
| `PLA-{id} {n}/{total}` | `PLA-482 2/3 Add retry policy type` | `PLA-482` | 2/3 |
| `[PLA-{id}] ({n} of {total})` | `[PLA-482] (1 of 3) Extract helper` | `[PLA-482` | 1/3 |
| `OPS-{id} part {n}` | `OPS-17 part 4 Rotate keys` | `OPS-17` | 4 |
| `PLA-{id}` | `PLA-482 Fix typo` | `PLA-482` | none |

As the second row shows, a group key can end up with half of a bracket pair. The display strips unpaired brackets from both ends of the group key.

# Templates that are rejected

The app refuses to save the templates below. The settings screen gives the reason in one line.

| Template | Reason |
|---|---|
| No `{id}` | The group key cannot be determined. |
| The same slot twice | It is unclear which one to use. |
| `{total}` without `{n}` | A length alone gives no order. |
| No character before `{id}` | It would match every number in a title. |
| A slot other than the three | The slot is undefined. |

# Applying several patterns

Patterns are tried from the top of the list, and the first match wins. Disabled patterns are skipped. A pull request never belongs to two groups.

# Scope and order

Groups form inside one section of the panel. A section is a category in the "For you" view and a repository in the "By repository" view. Pull requests with the same group key in different sections form separate groups.

Two or more pull requests with the same group key in one section form a group. A single one is shown as a normal row, with its sequence attached if it has one.

Inside a group, rows are ordered by sequence number, largest first.[^design-session] Pull requests with no sequence go to the end of the group, most recent activity first.

A group's position in its section comes from the most recent activity among its members. Groups and ungrouped rows are sorted together, most recent first.

# Later extension

Regular-expression patterns are not built in the first version.[^design-session] A saved pattern has a kind field so that they can be added later. The only kind in the first version is the fill-in template. [Value objects](value-objects.md) gives the stored form.

# Preview

The settings screen shows what the pattern being typed does to the current snapshot. The preview uses the same rules and returns one of three things: the pull requests that would group, the number that did not match, or the reason the template is rejected.

[^design-session]: User decisions from the design session
