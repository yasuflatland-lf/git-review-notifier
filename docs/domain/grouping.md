---
type: Domain Rule
title: Grouping
description: Rules that group pull requests by a title pattern and order them by sequence number.
tags: [domain, grouping, pattern]
generated: { by: "codex/gpt-6.3-astra", at: "2027-01-01T02:49:38Z" }
sources:
  - id: series-progress
    resource: Design session with the user (2027-01-01)
    title: User decisions on what series progress counts, when a length is required and where progress appears
  - id: issue-496
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/496
    title: "[3/8] Compute series progress in the domain"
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

A slot starts with `{` and ends with `}`, with no braces in the name. An empty or unfamiliar name counts as an unknown slot. Braces outside such pairs match literally (designer's call). The input field marks every known slot, even in a rejected template. Each slot's byte range includes both braces (designer's call).

Digits are ASCII `0` through `9` (designer's call). Each ordinary space in the template matches one or more Unicode whitespace characters, so two spaces require at least two whitespace characters (designer's call). Every other literal character matches itself, case-sensitively.

The template may match anywhere in the title. The leftmost match wins. From that point, each slot and space takes the longest stretch that still lets the rest of the template match (designer's call).

The group key is the text matched from the start of the template through `{id}`. For example, the template `PLA-{id} {n}/{total}` applied to the title `PLA-482 2/3 Add retry policy type` gives the group key `PLA-482`, position 2, and length 3. The matched byte range covers the whole match, including the text after `{id}` that the template matches (designer's call).

A title still matches without a sequence if the template omits `{n}`, the position is zero or exceeds the length, or either `{n}` or `{total}` exceeds the maximum for `u32` (designer's call). The app treats `{id}` as text, so its value never affects the sequence (designer's call).

# Examples

| Template | Title | Group key | Sequence |
|---|---|---|---|
| `PLA-{id} {n}/{total}` | `PLA-482 2/3 Add retry policy type` | `PLA-482` | 2/3 |
| `[PLA-{id}] ({n} of {total})` | `[PLA-482] (1 of 3) Extract helper` | `[PLA-482` | 1/3 |
| `OPS-{id} part {n}` | `OPS-17 part 4 Rotate keys` | `OPS-17` | 4 |
| `PLA-{id}` | `PLA-482 Fix typo` | `PLA-482` | none |

As the second row shows, a group key can end up with half of a bracket pair. The display strips unpaired brackets only from the two ends of the key. It pairs brackets in nesting order within the key, treating `()`, `[]`, `{}` and `<>` independently (designer's call).

# Templates that are rejected

The app refuses to save a list that holds an enabled pattern with one of the templates below. A switched-off pattern with one of these templates does not stop the list from being saved (designer's call). The settings screen gives the reason in one line.

| Template | Reason |
|---|---|
| No `{id}` | The group key cannot be determined. |
| The same slot twice | It is unclear which one to use. |
| `{total}` without `{n}` | A length alone gives no order. |
| No character before `{id}` | It would match every number in a title. |
| A slot other than the three | The slot is undefined. |

At least one literal character must precede `{id}`. A space counts, but another slot alone does not, so `{n}{id}` is rejected (designer's call).

The first unknown or repeated slot from the left takes priority. Otherwise the app checks for a missing `{id}`, then `{total}` without `{n}`, then a missing literal before `{id}` (designer's call).

# Applying several patterns

Patterns are tried from the top of the list, and the first match wins. The app skips disabled patterns and patterns it can no longer parse (designer's call). A pull request never belongs to two groups.

# Scope and order

Groups form inside one section of one panel tab. A section is a category in the "For you" view and a repository in the "By repository" view. Pull requests with the same group key in different sections or tabs form separate groups.

Two or more pull requests with the same group key in one section form a group. A single one is shown as a normal row, with its sequence attached if it has one.

Inside a group, rows are ordered by sequence number, largest first.[^design-session] Pull requests with no sequence go to the end of the group, most recent activity first.

A group's position in its section comes from the most recent activity among its members. During search, only matching rows determine the group's position. Groups and ungrouped rows are sorted together, most recent first. The [panel](../ui/panel.md) follows this order in both tabs and both views.

# Series progress

Series progress measures how much of the viewer's work is done. On the viewer's series it counts pull requests that are no longer open. On someone else's series it counts pull requests the viewer has reviewed.[^series-progress]

A series includes every pull request in the snapshot whose title gives the same group key, even across repositories (designer's call). Drafts, pull requests in muted repositories and pull requests by bots count like any other.[^issue-496]

## The viewer's pull requests

Without a length in the titles, the viewer's series has no progress.[^series-progress] To infer how many positions are done, the app requires all four conditions (designer's call).

1. No one else's pull request has the key.
2. Every pull request with the key has a sequence with a length.
3. All lengths agree.
4. Each position appears at most once.

The common length is the total. Subtracting the number of open pull requests from it gives the number done. For example, if only `3/5`, `4/5` and `5/5` are open, 2 of 5 are done. The snapshot holds only open pull requests, so a pull request closed without merging also counts as done (designer's call).

## Other people's pull requests

A personal review request counts as requested, even if the viewer reviewed the pull request before. Without a personal request, a pull request counts as reviewed if the snapshot records the viewer's latest review. A team request alone counts toward neither number.[^issue-496]

The total is requested plus reviewed. The reviewed count is the number done. If the total is zero, the key has no reviewing progress.[^issue-496]

## Progress in group headings

A group heading shows the progress of its series when available.[^series-progress] The visible rows determine which progress to show for the group key.

| Visible rows | Progress |
|---|---|
| The viewer wrote every pull request | Progress on the viewer's pull requests |
| The viewer wrote none of the pull requests | Progress on reviews of other people's pull requests |
| The viewer wrote some but not all of the pull requests | None (designer's call) |

Search filters the rows without changing the series counts. If any fetched set reaches its limit of 100 pull requests, the snapshot may be incomplete, so no group shows progress (designer's call).

The app does not save whether a set reached its limit. After the app starts, no group shows progress until a sync succeeds (designer's call).

# Later extension

Regular-expression patterns are not built in the first version.[^design-session] A saved pattern has a kind field so that they can be added later. The only kind in the first version is the fill-in template. [Value objects](value-objects.md) gives the stored form.

# Preview

The settings screen shows what the pattern being typed does to the current snapshot. For a rejected template, the preview returns the reason. Otherwise it returns the groups and the number of pull requests that did not match (designer's call).

The preview lists every key that matched, including keys with a single member (designer's call). Keys appear in the order they first occur in the snapshot. Within each key, the preview orders members by sequence number, largest first. Members without a sequence go last. They keep their input order, as do members with the same position (designer's call, since the preview has no activity time).

[^design-session]: User decisions from the design session
[^series-progress]: User decisions on series progress, 2027-01-01
[^issue-496]: Compute series progress in the domain, issue #496
