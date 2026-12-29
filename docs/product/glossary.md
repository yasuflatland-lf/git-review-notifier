---
type: Glossary
title: Glossary
description: Terms shared by the screens, this specification, and the code.
tags: [product, ubiquitous-language]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-29T07:39:33Z" }
sources:
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
---

Screen copy, specification text, and code names all use the terms in these tables. The terms come from the design session.[^design-session] Add a term here before using it anywhere else. Most code names are domain types defined in [Value objects](../domain/value-objects.md). `SyncPullRequests` is an application procedure, and `Section` and `Row` are nodes of the display tree; [Layers](../architecture/layers.md) defines both.

# People and places

| Term | Meaning | Code name |
|---|---|---|
| Viewer | The person logged in to the app | `Viewer` |
| Account | A host and a login name. The first version has one. | `Account` |
| Host | A GitHub host. The first version supports github.com only. | `Host` |
| Actor | A person or bot that did something on a pull request | `Actor` |
| Bot | An account GitHub identifies as a bot | `ActorKind::Bot` |

# Turn and category

| Term | Meaning | Code name |
|---|---|---|
| Your turn | The state of a pull request where the viewer acts next. The specification uses this term for what the design session also called "awaiting response". | `Attention` |
| Category | The kind of turn. One of the four below. | `AttentionCategory` |
| Reply or fix | The viewer's pull request has unanswered activity | `Respond` |
| Review | Someone else's pull request, with a review requested from the viewer personally | `Review` |
| Approved | The viewer's pull request has one or more approvals and no unanswered activity | `Approved` |
| Team request | Someone else's pull request, with a review requested from a team the viewer belongs to and no request to the viewer by name | `TeamRequest` |
| Badge count | The number on the tray icon: how many pull requests are counted | `BadgeCount` |
| Counted | Included in the badge count | The counted flag of `Attention` |
| Muted repository | A repository the viewer has switched notifications off for. Its pull requests are still shown. They are not counted. | `MutedRepositories` |
| Language preference | The display language the viewer chose: match the system, or one language | `LanguagePreference` |
| Search query | The words the viewer types into the panel's search field to narrow the list | `SearchQuery` |

# Actions and merge readiness

| Term | Meaning | Code name |
|---|---|---|
| Action | What an actor did toward the viewer: requested a review, replied, requested changes, or approved | `Action` |
| Personal request | A review request addressed to the viewer by name | `ReviewRequestTarget::Me` |
| Merge readiness | Whether an approved pull request can be merged now: ready, blocked, or waiting | `MergeReadiness` |
| Blocker | A reason the pull request is blocked that the viewer can fix: a conflict, failed checks, or a branch behind its base | `Blocker` |
| Wait reason | A reason the pull request cannot be merged that the viewer cannot fix: missing approvals, running checks, and so on | `WaitReason` |

# Fetching and notifying

| Term | Meaning | Code name |
|---|---|---|
| Snapshot | The state of every open pull request involving the viewer, fetched at one moment | `Snapshot` |
| Sync | One pass that fetches a snapshot, compares it with the previous one, and updates notifications and the display | `SyncPullRequests` |
| Activity event | One action or state change derived from the difference between two snapshots | `ActivityEvent` |
| Open target | The URL the browser opens when the viewer clicks a notification or a row | `OpenTarget` |
| New-activity dot | A mark on a pull request that had an activity event since the viewer last closed the panel | The new-activity flag of `Row` |
| Absence summary | A single notification shown in place of individual ones right after launch or wake | `AbsenceSummary` |

# Grouping

| Term | Meaning | Code name |
|---|---|---|
| Pattern | A rule that extracts a group key and a sequence number from a pull request title. The first version uses fill-in templates. | `PatternTemplate` |
| Group key | The name of a group, taken from the title by a pattern. Example: `PLA-482` | `GroupKey` |
| Sequence | The `2` and `3` in `2/3`. Used for ordering. | `Sequence` |
| Group | The pull requests in one section that share a group key | `Group` |
| Section | A block of the panel under one heading: a category in one view, a repository in the other | `Section` |

[^design-session]: User decisions from the design session
