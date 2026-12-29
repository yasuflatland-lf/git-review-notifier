---
type: Domain Model
title: Value objects
description: The types of the domain layer and the invariants each one keeps.
tags: [domain, ddd, value-object]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-29T07:39:33Z" }
sources:
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
---

The domain layer wraps strings, numbers, and booleans in types that carry meaning, and passes those types around. The user asked for the value objects to be organized this way.[^design-session] Type names match the code names in the [Glossary](../product/glossary.md). [Layers](../architecture/layers.md) shows where the domain layer sits.

# Shared rules

- A value object never changes after it is created. To change it, create a new one.
- Two value objects are equal when their contents are equal.
- Invariants are checked at creation. A value that breaks them cannot exist, so code that receives one does not check again.
- At a layer boundary (to the screen, to a file, from GitHub) values are converted to and from transfer types made for that boundary. Value objects do not leave the domain as they are.

# People and places

| Type | Contents | Invariant |
|---|---|---|
| `Host` | A GitHub host | Not empty. The first version can only create github.com. |
| `Login` | A login name | Not empty |
| `Account` | A `Host` and a `Login` | None |
| `Viewer` | The `Account` a sync runs for | None |
| `RepositoryName` | Owner name and repository name | Neither is empty |
| `PullRequestRef` | `Host`, `RepositoryName`, and pull request number | The number is 1 or more |
| `Actor` | `Login`, kind (human or bot), avatar URL | None |

`PullRequestRef` includes the `Host` so that references stay unique once the app handles more than one host.[^design-session]

# Actions and turn

| Type | Values | Notes |
|---|---|---|
| `Action` | Review requested, replied, changes requested, approved | One to one with the action badges on screen |
| `ReviewRequestTarget` | The viewer, or a team | A team carries no name in the first version. [GitHub integration](../architecture/github-integration.md) explains why. |
| `AttentionCategory` | Reply or fix, review, approved, team request | Defined in [Attention rules](attention.md) |
| `Attention` | `AttentionCategory`, counted or not | A team request is never counted, and neither is a pull request in a muted repository |
| `BadgeCount` | An integer, 0 or more | Built from the number of counted pull requests |
| `MutedRepositories` | A set of `RepositoryName` with its `Host` | No repository appears twice |

# Merge readiness

| Type | Values | Invariant |
|---|---|---|
| `MergeReadiness` | Ready, blocked, waiting | Blocked holds one or more `Blocker`. Waiting holds one or more `WaitReason`. |
| `Blocker` | Conflict, failed checks, behind base | Failed checks holds one or more `FailedCheck` |
| `WaitReason` | More approvals needed, checks running, draft, computing, unknown | None |
| `FailedCheck` | Check name and an `OpenTarget` | The name is not empty |

[Merge readiness](merge-readiness.md) defines them.

# Grouping

| Type | Contents | Invariant |
|---|---|---|
| `PatternTemplate` | A parsed fill-in template | Not one of the rejected forms in [Grouping](grouping.md) |
| `PatternKind` | Fill-in template | Regular expressions join later |
| `PatternRule` | `PatternKind`, the source text, enabled or not | The unit stored in settings |
| `GroupKey` | A group name | Not empty |
| `Sequence` | Position, and length when present | Position is 1 or more. With a length, position does not exceed it. |
| `Group` | A `GroupKey` and its ordered pull requests | Holds two or more pull requests |

A title such as `PLA-482 5/3` has a position past its length, so no `Sequence` can be created. That pull request goes to the end of its group as one with no sequence.

# Search

| Type | Contents | Invariant |
|---|---|---|
| `SearchQuery` | The words of the viewer's query, in lower case | No word is empty. A query with no words means no search. |

# Events and notifications

| Type | Contents | Invariant |
|---|---|---|
| `ActivityEvent` | Kind, `PullRequestRef`, actor when there is one, `OpenTarget`, time, count | Count is 1 or more |
| `OpenTarget` | A URL for the browser | An https URL on the same host as the `Host` |
| `Notification` | First line, second line, `OpenTarget` when there is one | The first line is not empty |
| `AbsenceSummary` | Number of events | 1 or more |

`OpenTarget` checks the host so that the app never opens an arbitrary URL found in fetched data. A failed check whose result page is on another host, such as an external CI service, gets the pull request's checks tab on GitHub as its `OpenTarget`.

# Points in time

| Type | Contents | Invariant |
|---|---|---|
| `Timestamp` | A time in UTC | None |
| `PullRequestSnapshot` | The state of one pull request at one moment: title, author, draft or not, review request targets, each reviewer's latest opinion, the last comment of each unresolved thread, top-level comments, time of the latest push, the inputs to merge readiness, and the identifiers of comments and reviews already seen | Identified by `PullRequestRef` |
| `Snapshot` | Fetch time, `Viewer`, and a set of `PullRequestSnapshot` | No two share a `PullRequestRef` |

# Language

| Type | Values | Invariant |
|---|---|---|
| `Locale` | A language tag, such as `en` or `ja` | Names a language the app ships |
| `LanguagePreference` | Match system, or one `Locale` | Defined in [Languages](../ui/languages.md) |

The domain layer stores the preference and returns no text in any language.

# Aggregates

Two things have an identity and change over time.

| Aggregate | Identity | Holds | Changed by |
|---|---|---|---|
| Tracked pull requests | `Account` | The latest `Snapshot`, the time the panel was last closed, and for each pull request its last evaluated `MergeReadiness` and the time of its latest activity event | A sync, closing the panel |
| Settings | `Account` | The ordered list of `PatternRule`, the `MutedRepositories`, the bots treated like humans, the `LanguagePreference`, the chosen view | The settings screen |

# Functions that carry the rules

These functions take value objects and return value objects. A function that needs the time receives the current time as an argument.

| Function | Takes | Returns | Defined in |
|---|---|---|---|
| Classify | `PullRequestSnapshot`, `Viewer`, settings, the pull request's `MergeReadiness` | `Attention`, or nothing | [Attention rules](attention.md) |
| Evaluate merge readiness | `PullRequestSnapshot`, the previous `MergeReadiness` | `MergeReadiness` | [Merge readiness](merge-readiness.md) |
| Derive events | The previous and current `Snapshot`, settings, current time | A list of `ActivityEvent`, or an `AbsenceSummary` | [Activity events](activity-events.md) |
| Batch notifications | A list of `ActivityEvent`, the `MutedRepositories` | A list of `Notification` | [Notifications](../ui/notifications.md) |
| Match | A classified pull request, a `SearchQuery` | Whether it matches, and the matched ranges in its title, reference, and actor names | [Panel](../ui/panel.md) |
| Group and order | Classified pull requests that match the `SearchQuery`, the list of `PatternRule`, the chosen view, each pull request's latest event time, the time the panel was last closed | A display tree of sections, groups, and rows, with the new-activity flag set on each row and the matched ranges marked | [Grouping](grouping.md) |
| Count | Classified pull requests | `BadgeCount` | [Attention rules](attention.md) |

[^design-session]: User decisions from the design session
