---
type: Domain Model
title: Value objects
description: The types of the domain layer and the invariants each one keeps.
tags: [domain, ddd, value-object]
generated: { by: "codex/gpt-6.3-astra", at: "2027-01-02T02:12:34Z" }
sources:
  - id: issue-550
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/550
    title: "[1/6] Pass the reference to the screen in parts"
  - id: issue-522
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/522
    title: "[5/6] Fade old rows in the panel"
  - id: fading
    resource: Design session with the user (2027-01-01)
    title: User decisions on fading of old rows
  - id: issue-519
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/519
    title: "[2/6] Store when old rows fade per account"
  - id: issue-481
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/481
    title: "[2/7] Store the dark appearance levels per account"
  - id: row-summary
    resource: Design session with the user (2027-01-01)
    title: Pull request summaries and details
  - id: issue-404
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/404
    title: Derive the DTO and store copies of domain enums from one macro
  - id: issue-402
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/402
    title: "[31/50] Move shortcut normalization and display out of the settings screen"
  - id: issue-401
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/401
    title: "[30/50] Map access scopes to GitHub scope names in one place"
  - id: issue-399
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/399
    title: Add the Excerpt value object
  - id: issue-398
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/398
    title: Move failed check classification and push retention into the domain
  - id: issue-397
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/397
    title: Move thread participation and seen identifiers into the domain
  - id: issue-396
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/396
    title: Move the departure cutoff and the sync failure policy into the domain
  - id: issue-395
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/395
    title: Parse each pattern template once, when the rule is built
  - id: issue-394
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/394
    title: Evaluate and classify a snapshot in one domain function
  - id: issue-361
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/361
    title: Count only the viewer's own commits as their latest push
  - id: issue-324
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/324
    title: Derive merge and close events and their notifications
  - id: issue-332
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/332
    title: Add the domain types, ports and panel state field for the update notice
  - id: issue-318
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/318
    title: Model review threads as a value object and store the viewer's latest review
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: review-follow-up
    resource: Design session with the user (2026-12-31)
    title: User decisions on review follow-up
---

The domain layer wraps strings, numbers, and booleans in types that carry meaning, and passes those types around. The user asked for the value objects to be organized this way.[^design-session] Type names match the code names in the [Glossary](../product/glossary.md). [Layers](../architecture/layers.md) shows where the domain layer sits.

# Shared rules

- A value object never changes after it is created. To change it, create a new one.
- Two value objects are equal when their contents are equal.
- Invariants are checked at creation. A value that breaks them cannot exist, so code that receives one does not check again.
- At an external boundary (to the screen, to a file, from GitHub) values are converted to and from transfer types made for that boundary. Value objects are never serialized or sent to the screen as they are. Adapters take and return them through the ports and convert at the external boundary. When a transfer or stored enum copies a domain enum variant for variant and none of the variants carry data, declare it with `mirror_enum!`. The domain crate exports this macro, which generates the conversions.[^issue-404]

# People and places

| Type | Contents | Invariant |
|---|---|---|
| `Host` | A GitHub host | Not empty. The first version can only create github.com. |
| `Login` | A login name | Not empty |
| `Account` | A `Host` and a `Login` | None |
| `AccessScope` | Private repositories included, or public only | Lists the choices in order, default first, and gives the other choice for either scope.[^issue-401] |
| `Viewer` | The `Account` a sync runs for | None |
| `RepositoryName` | Owner name and repository name | Neither is empty |
| `PullRequestRef` | `Host`, `RepositoryName`, and pull request number | The number is 1 or more |
| `Actor` | `Login`, kind (human or bot), avatar URL | None |
| `KnownBots` | Each bot login seen during a sync and whether the viewer treats it like a human | No login appears twice |

`PullRequestRef` includes the `Host` so that references stay unique once the app handles more than one host.[^design-session]

# Actions and turn

| Type | Values | Notes |
|---|---|---|
| `Action` | Review requested, replied, changes requested, approved | One to one with the action badges on screen |
| `ReviewRequestTarget` | The viewer, or a team | A team carries no name in the first version. [GitHub integration](../architecture/github-integration.md) explains why. |
| `AttentionCategory` | Reply or fix, review, approved, review follow-up, team request | Defined in [Attention rules](attention.md) |
| `Attention` | `AttentionCategory` and `Counted` | A review follow-up is never counted.[^review-follow-up] The same applies to team requests and pull requests in muted repositories. |
| `Counted` | Counted toward the badge, or not | |
| `Muted` | The repository is muted, or not | |
| `BadgeCount` | An integer, 0 or more | Built from the number of counted pull requests |
| `MutedRepositories` | A set of `RepositoryName` with its `Host` | No repository appears twice |

# Merge readiness

| Type | Values | Invariant |
|---|---|---|
| `MergeReadiness` | Ready, blocked, waiting | Ready records whether a non-required check failed. Blocked holds one or more `Blocker`. Waiting holds one or more `WaitReason`. |
| `Blockers` | One or more `Blocker` | Not empty. In the order of the Blockers table in [Merge readiness](merge-readiness.md#blockers). |
| `BlockerKind` | Conflict, failed checks, behind base | Ordered as the Blockers table |
| `Blocker` | Conflict, failed checks, behind base | Failed checks holds one or more `FailedCheck` |
| `WaitReason` | More approvals needed, checks running, draft, computing, unknown | None |
| `FailedCheck` | Check name and an `OpenTarget` | The name is not empty |
| `StatusState` | Error, expected, failure, pending or success | Applies to both a status context and the check rollup |
| `CheckRunConclusion` | Action required, cancelled, failure, neutral, skipped, stale, startup failure, success or timed out | None |
| `CheckResult` | A check run with an optional `CheckRunConclusion`, or a status context with a `StatusState` | A run can have no conclusion yet |
| `FetchedCheck` | Check name, `CheckResult` and an optional `OpenTarget`.[^issue-398] | Only failed checks require a name |

[Merge readiness](merge-readiness.md) defines them.

# Grouping

| Type | Contents | Invariant |
|---|---|---|
| `PatternTemplate` | A parsed fill-in template | Not one of the rejected forms in [Grouping](grouping.md) |
| `PatternKind` | Fill-in template | Regular expressions join later |
| `PatternRule` | `PatternKind`, the source text, enabled or not, and the result of parsing the text | The unit stored in settings |
| `PatternList` | An ordered list of `PatternRule`, built when the viewer saves patterns from the settings screen | No enabled rule has a rejected template when the list is built. Settings keep the saved rules as `PatternRule`. A saved rule the app can no longer parse is kept and skipped, as [Grouping](grouping.md) says.[^issue-395] |
| `GroupKey` | A group name | Not empty |
| `Sequence` | Position, and length when present | Position is 1 or more. With a length, position does not exceed it. |
| `ProgressKind` | What counts as done | `Merged` for the viewer's pull requests or `Reviewed` for other people's |
| `SeriesProgress` | A `ProgressKind` and two `u32` counts, `done` and `total` | `total` is at least 1 and `done` does not exceed `total`. |
| `SeriesProgressIndex` | Two maps from `GroupKey` to `SeriesProgress` | The authored map holds only `Merged` progress and the reviewing map only `Reviewed` progress. A key appears in at most one map. |
| `Group` | A `GroupKey` and its ordered pull requests | Holds two or more pull requests, each appearing once (designer's call). A group left by search holds one or more pull requests, each appearing once. |

A title such as `PLA-482 5/3` has a position past its length, so no `Sequence` can be created. That pull request goes to the end of its group as one with no sequence.

# Search

| Type | Contents | Invariant |
|---|---|---|
| `SearchQuery` | The words of the viewer's query, in lower case | No word is empty. A query with no words means no search. |

# Events and notifications

| Type | Contents | Invariant |
|---|---|---|
| `SearchCutoffs` | An optional `Timestamp` for each search (authored, requested and reviewed)[^issue-396] | The oldest readable update time for a search that reached its limit, or nothing |
| `DetailRequest` | Not needed, succeeded or failed | Describes the request even if the app could not convert the response |
| `Refresh` | A `PullRequestRef`, a `DetailRequest` and an optional `PullRequestSnapshot` | When present, the entry has the same reference |
| `Departure` | `PullRequestRef`, `DepartureOutcome` and the `Actor` who merged or closed the pull request, if known[^issue-324] | None |
| `DepartureOutcome` | Merged or closed | Closed means closed without merging |
| `Ownership` | Viewer or other author (`Actor`) | The author is the person who wrote the pull request |
| `EventKind` | Review requested, replied (number of new comments), changes requested (number of new comments), approved (`MergeReadiness` at that moment), became mergeable, became blocked (the `Blocker` and `ApprovalStatus`), merged (`Ownership`) or closed | A comment count is 0 or more |
| `ApprovalStatus` | Before approval or approved | Approved means at least one approval stands |
| `ActivityEvent` | `EventKind`, `PullRequestRef`, pull request title, actor when there is one, `OpenTarget`, `Timestamp` | None |
| `OpenTarget` | A URL for the browser | An https URL on the same host as the `Host` |
| `Notification` | A `NotificationContent` and a `NotificationTarget`. The `NotificationIcon` is derived from the content. | Batched review requests, more departures and the absence summary open the panel. The other cases open an `OpenTarget`. Pull request activity has at least one action. |
| `NotificationContent` | One of the nine cases below | None |
| `Headline` | One of fifteen cases derived from `NotificationContent` | None |
| `NotificationIcon` | Approved, mergeable, reply, or pull request | None |
| `NotificationTarget` | An `OpenTarget` or the panel | None |
| `AbsenceSummary` | Number of events | 1 or more |

| Notification content | Values |
|---|---|
| Pull request activity | `PullRequestRef`, title, one `Action` per `Actor` with the heaviest first, and a detail (repository, comment count, or `MergeReadiness`) |
| Became mergeable | `PullRequestRef` and title |
| Became blocked | `PullRequestRef`, title, `Blocker` and `ApprovalStatus` |
| Review requests | `Actor`, number of pull requests and scope (a group in a repository, one repository, or a number of repositories) |
| Merged | `PullRequestRef`, title, optional actor and `Ownership` |
| Closed | `PullRequestRef`, title and optional actor |
| More departures | Number of merges and closes beyond the individual notifications |
| Absence summary | Number of updates excluding departures |
| Update available | `AppVersion` |

`OpenTarget` checks the host so that the app never opens an arbitrary URL found in fetched data. An open target cannot include a user name, a password, or a port other than the default (designer's call). A failed check whose result page is on another host, such as an external CI service, gets the pull request's checks tab on GitHub as its `OpenTarget`.

# Update notice

The [update check](../architecture/update-check.md) compares versions and remembers the result across logins.[^issue-332]

| Type | Contents | Invariant |
|---|---|---|
| `AppVersion` | Major, minor and patch as three `u64` values | Three decimal numbers separated by dots, without leading zeros except for zero itself. Compare the numbers in order. |
| `UpdateState` | Two optional `AppVersion` values | `latest` is the result of the last successful check. `announced` is the highest version the app sent a notification for. Either can be higher. |

# Points in time

| Type | Contents | Invariant |
|---|---|---|
| `Timestamp` | A time in UTC | None |
| `Millis` | A signed length of time in milliseconds | None |
| `DiscussionCounts` | Total comments and unresolved review threads seen in the list step (designer's call) | None |
| `CommentId` | The GitHub node ID of a comment or, for a review summary, the review's node ID (designer's call) | None |
| `Excerpt` | The start of a comment as one line.[^issue-399] | Whitespace collapsed to single spaces, no leading or trailing whitespace, at most 200 characters |
| `BranchCommit` | Optional author and committer logins, `CommittedViaWeb`, `MergeCommit`, and the commit time.[^issue-361] | Each login is absent when GitHub links no account to that role |
| `CommittedViaWeb` | Whether the commit was made on GitHub's site.[^issue-361] | Yes or no |
| `MergeCommit` | Whether the commit has two or more parents.[^issue-361] | Yes or no |
| `ViewerTookPart` | Whether the viewer wrote a submitted comment among those checked for participation | Yes or no |
| `ReviewThread` | The last submitted comment found in the thread and `ViewerTookPart`.[^issue-318] | Requires a comment |
| `CommentState` | Submitted or pending | Only submitted comments count toward participation and selection |
| `ThreadStart` | The optional author login and `CommentState` of the comment a reply points to | The start can fall outside the fetched comments |
| `ThreadComment` | `CommentId`, optional author login, `CommentState` and optional `ThreadStart` | One per fetched thread comment |
| `ThreadSelection` | The position of the last submitted comment and `ViewerTookPart`.[^issue-397] | Positions start at zero, oldest first |
| `PullRequestSnapshot` | The state of one pull request at one moment: title, author, draft or not, review request targets, each reviewer's latest opinion, unresolved review threads, the optional time of the viewer's latest submitted review, top-level comments, optional `DiscussionCounts`, time of the viewer's latest push, the inputs to merge readiness, and the identifiers of comments and reviews already seen | Identified by `PullRequestRef` |
| `Snapshot` | Fetch time, `Viewer`, and a set of `PullRequestSnapshot` | No two share a `PullRequestRef` |

# Language

| Type | Values | Invariant |
|---|---|---|
| `ShippedLocales` | The language tags the app ships | Not empty, contains `en`, no empty tag, no tag twice |
| `Locale` | A language tag, such as `en` or `ja` | Names a language the app ships |
| `LanguagePreference` | Match system, or one `Locale` | Defined in [Languages](../ui/languages.md) |

The domain and application layers pass values and a `Locale`. [Layers](../architecture/layers.md) describes where those values become localized text.

# Settings

| Type | Contents | Invariant |
|---|---|---|
| `View` | For you, or by repository | None |
| `AppearanceLevel` | A whole number | From 0 to 100 inclusive.[^issue-481] |
| `DarkAppearance` | One `AppearanceLevel` for the background and one for the text | Both default to 50.[^issue-481] |
| `FadeDays` | A whole number of days without activity | From 1 to 365 inclusive (designer's call). The viewer types the number.[^fading] |
| `Fading` | `On` or `Off`, each with a `FadeDays` | Rows fade after that number of days without activity, and fading can be switched off.[^fading] Off keeps the number for the next time.[^issue-519] The default is on at 30 days (designer's call). |
| `Shortcut` | A key combination | At least one modifier and one non-modifier key. `Shortcut` stores the key by position without the `Key` or `Digit` prefix and gives the label printed on a US keyboard.[^issue-402] |
| `CollapseKey` | A `SectionKey` alone or a `SectionKey` with a `GroupKey` for a group inside that section | None |
| `CollapseState` | The sections and groups the viewer collapsed, each named by a `CollapseKey` | No key appears twice |

# Aggregates

Two things have an identity and change over time.

| Aggregate | Identity | Holds | Changed by |
|---|---|---|---|
| Tracked pull requests | `Account` | The latest `Snapshot`, the time the panel was last closed, and for each pull request its last evaluated `MergeReadiness` and the time of the latest sync that detected activity on it | A sync, closing the panel |
| Settings | `Account` | The ordered list of `PatternRule`, the `MutedRepositories`, `KnownBots`, `LanguagePreference`, `DarkAppearance`, `Fading`, `View`, `CollapseState`, launch at login and a `Shortcut` when set | The settings screen, the panel and sync |

If the settings file omits `dark_appearance`, the app uses the defaults without logging a warning. If either level falls outside the allowed range, the app logs a warning and uses the defaults for both. In either case, it keeps the account's other settings.[^issue-481]

The version 1 settings file stores `fading` as an object with `on` and `days`. If `fading` is absent, the app uses the default without a warning. If `days` is out of range, the app logs one warning and uses the default number of days. It keeps the saved `on` value. Both cases preserve all other settings, including patterns.[^issue-519]

The tracked pull requests aggregate records a sync only when the snapshot's `Viewer` matches the aggregate's `Account`. Otherwise, the aggregate stays unchanged (designer's call).

The aggregate evaluates and classifies a fetched snapshot only when its `Viewer` matches the aggregate's `Account`. For Group and order, it lists each classified pull request in the stored snapshot with its `Attention`, `MergeReadiness` and new-activity flag.[^issue-394]

# Display tree

Group and order returns a `DisplayTree` for the [Panel](../ui/panel.md).

| Type | Contents |
|---|---|
| `DisplayTree` | Separate lists of ordered sections for "To do" and "Watching". The tree reports whether any "Watching" row has new activity and gives the total matches across both lists when a query is set. |
| `Section` | `SectionKey`, number of rows in the section, `Muted`, `Collapsed` and ordered entries |
| `SectionKey` | An `AttentionCategory` or a `RepositoryName` |
| `Entry` | A `Row` or a `Group` |
| `Group` | `GroupKey`, ordered rows, `Collapsed`, an optional shared `RepositoryName` and optional `progress` of type `SeriesProgress`. Only the "For you" view includes the repository name, and only when all members share it before filtering. |
| `RepositoryText` | The owner with its trailing slash and the repository name, each as `MarkedText`. `from_full_name` splits after the first slash and returns `None` if there is no slash.[^issue-550] |
| `ReferenceText` | The pull request number (`#number`) as `MarkedText`, preceded by `RepositoryText` in "For you" and the settings preview. `is_marked` is true when any part has a match.[^issue-550] |
| `Row` | `PullRequestRef`, reference as `ReferenceText`,[^issue-550] title as `MarkedText`, `Sequence` when present, `NewActivity`, `Muted`, `ViewerAuthored`, `OpenTarget`, an optional `RowSummary`, actor lines and an optional status line. `fades_at` is the optional `Timestamp` when the row starts to fade.[^issue-522] `show_reference` marks a repeated title. `details_matched` means only the details show a search match.[^row-summary] |
| `ReferenceVisibility` | Details only or always. The domain compares the titles shown in the [panel](../ui/panel.md#row) after grouping and search (designer's call). |
| `RowSummary` | A `RowSignal`, an optional lead actor with a marked name, the number of other people, a `Timestamp` and an `OpenTarget`. Only unanswered activity can carry blockers for the separate mark. [Row summary](../ui/panel.md#row-summary) defines the choices (designer's call). |
| `RowSignal` | The action or status that supplies the summary label. A reply carries its count, a review request carries its target and a status carries `MergeReadiness`. |
| `Collapsed` | Whether the section or group is collapsed |
| `NewActivity` | Whether an event arrived since the panel was last closed |
| `ViewerAuthored` | Whether the viewer wrote the pull request |
| `ActorLine` | One of four activities with a `Timestamp` and an `OpenTarget`. Review requested: the `Actor` and the `ReviewRequestTarget`. Replied: the `Actor`, the number of unanswered comments (1 or more) and an `Excerpt` when it is not empty. Changes requested: the `Actor`. Approved: one or more approvers. Each actor's name is a `MarkedText`. |
| `StatusLine` | `MergeReadiness` and the `OpenTarget` for the status |
| `MarkedText` | Text and the ranges the query matched in it, used for titles, parts of a reference and actor names.[^issue-550] Each range lies on character boundaries and is not empty. The ranges are in ascending order and neither overlap nor touch (designer's call). `split_at` splits the text at a byte offset and divides any match that crosses it. An offset inside a character or past the end returns `InvalidTextRange`.[^issue-550] |

During search the display tree keeps only matching rows in each group. The screen adapter counts the visible rows.

# Functions that carry the rules

These functions take value objects and return value objects. A function that needs the time receives the current time as an argument.

| Function | Takes | Returns | Defined in |
|---|---|---|---|
| Classify | `PullRequestSnapshot`, `Viewer`, `KnownBots`, `MutedRepositories`, the pull request's `MergeReadiness` | `Attention`, or nothing | [Attention rules](attention.md) |
| Select the thread comment | `ThreadComment` values in order from oldest to newest and the `Viewer` | A `ThreadSelection`, or nothing if no comment was submitted | [GitHub integration](../architecture/github-integration.md#fields-read-from-a-pull-request) |
| Accumulate seen identifiers | The current `PullRequestSnapshot`, the previous one if any and the selected `CommentId` values from all fetched threads, including resolved threads | The current snapshot with all previously seen identifiers plus those of the selected thread comments, top-level comments and opinions | [Activity events](activity-events.md#telling-new-from-old) |
| Retain the viewer's latest push | The previous `PullRequestSnapshot`, if any, and the latest qualifying `Timestamp` from the current commits, if any | The latest valid `Timestamp`, or nothing | [Attention rules](attention.md#the-viewers-latest-push) |
| Current viewer push | The author (`Actor`), a list of `BranchCommit` values, `Viewer`, the pull request's update time (`Timestamp`) and the previous `PullRequestSnapshot`, if any | The later of the latest qualifying commit time and the valid saved push time, or nothing if neither exists | [Attention rules](attention.md#the-viewers-latest-push) |
| Pick the failed checks | A list of `FetchedCheck` values and the pull request's `OpenTarget` | `FailedChecks` in fetch order, using the checks tab for missing targets, or a `ValueError` | [Merge readiness](merge-readiness.md#check-rollup) |
| Evaluate merge readiness | `PullRequestSnapshot` and the previous `MergeReadiness`, if any | `MergeReadiness` | [Merge readiness](merge-readiness.md) |
| Pick departure lookups | Previous and current `Snapshot`, `SearchCutoffs` and `Viewer` | Missing pull requests eligible for lookup, in `PullRequestRef` order | [Sync strategy](../architecture/sync-strategy.md#fetch-steps) |
| Assemble a snapshot | Fetch time, `Viewer`, the previous `Snapshot` if any and a list of `Refresh` values | A `Snapshot` or a `RefreshError` | [Sync strategy](../architecture/sync-strategy.md#failure-handling) |
| Derive events | For the previous and current sync, each `PullRequestSnapshot` with its `Attention` when classified and its `MergeReadiness`. Also a list of `Departure`, the previous fetch time, `Viewer`, `KnownBots`, `MutedRepositories` and current time | The `ActivityEvent` list, an `AbsenceSummary` when the sync is an absence and the count is positive, and the current sync time for each open pull request that had an event, muted repositories included. Departures do not count toward the `AbsenceSummary` and get no recorded sync time. During an absence the list holds only merged and closed events. | [Activity events](activity-events.md) |
| Batch notifications | A list of `ActivityEvent`, the `AbsenceSummary` when present, `MutedRepositories`, and each pull request's `GroupKey` when it has one | A list of `Notification` | [Notifications](../ui/notifications.md) |
| Choose a headline | `NotificationContent` | An optional `Headline` | [Notifications](../ui/notifications.md) |
| Resolve language | `LanguagePreference`, OS language tags in order, `ShippedLocales` | A `Locale` | [Languages](../ui/languages.md) |
| List repositories | The current `Snapshot` when available, `MutedRepositories` and a `SearchQuery` | Repositories that are muted or have an open pull request, filtered by the query and sorted alphabetically by owner and then name, ignoring case. Each entry includes the name as `MarkedText`, the number of open pull requests and whether the repository is muted. | [Settings](../ui/settings.md) |
| Match | A classified pull request's searchable fields (title, repository name, number, actor names) and a `SearchQuery` | Each field as `MarkedText`, or nothing | [Panel](../ui/panel.md) |
| Group keys | The ordered list of `PatternRule` and a `Snapshot` | The `GroupKey` of each pull request whose title matches | [Grouping](grouping.md) |
| Series progress (`series_progress`) | The ordered list of `PatternRule` and a `Snapshot` | A `SeriesProgressIndex` | [Grouping](grouping.md#series-progress) |
| Group and order | Classified pull requests keyed by `PullRequestRef` (designer's call), each with its `PullRequestSnapshot`, `Attention`, `MergeReadiness` and [new-activity flag](activity-events.md#new-activity) from the tracked pull requests aggregate, plus `Viewer`, `KnownBots`, the ordered list of `PatternRule`, `SeriesProgressIndex`, `MutedRepositories`, `CollapseState`, `View`, `SearchQuery` and `Fading` | A `DisplayTree` of ordered sections, groups and rows. Group and order divides rows by `Counted` and forms groups within each section of each tab. It then applies Match and keeps only the pull requests that match the query. Each row carries its new-activity flag and marks matches in the title, reference and actor names. Each row carries the time it starts to fade (see [faded rows](../ui/panel.md#faded-rows)) unless fading is off, the query has words, or the row has new activity or no summary. The tree includes a match count when the query has words. | [Grouping](grouping.md) |
| Preview rows | One preview group, the tracked pull requests and `MutedRepositories` | The group key, the repository if all members share it, and a `Row` for each member in the snapshot, in group order. With no snapshot the rows are empty. Each row marks the pattern match in the title and shows `owner/name #number` without marks. It carries the sequence, new-activity and muted flags, whether the viewer is the author, and the pull request's open target. It has no summary, actor lines or status line. | [Grouping](grouping.md) |
| Count | Classified pull requests | `BadgeCount` | [Attention rules](attention.md) |

[^issue-394]: Snapshot evaluation and classification, issue #394
[^issue-332]: Update notice, issue #332
[^design-session]: User decisions from the design session
[^issue-318]: Review thread and snapshot fields, issue #318
[^review-follow-up]: User decisions on review follow-up
[^issue-324]: Merge and close notifications, issue #324
[^issue-361]: Count only the viewer's own commits as their latest push, issue #361
[^issue-395]: User decision on keeping saved patterns, 2026-12-31, issue #395
[^issue-396]: Move the departure cutoff and the sync failure policy into the domain, issue #396
[^issue-397]: Move thread participation and seen identifiers into the domain, issue #397
[^issue-398]: Move failed check classification and push retention into the domain, issue #398
[^issue-399]: Add the `Excerpt` value object, issue #399
[^issue-401]: User decision on access scopes, 2026-12-31, issue #401
[^issue-402]: Shortcut recording and key labels, issue #402
[^issue-404]: Derive the DTO and store copies of domain enums from one macro, issue #404

[^row-summary]: Design session with the user (2027-01-01)
[^issue-481]: Store the dark appearance levels per account, issue #481
[^fading]: User decisions on fading of old rows, 2027-01-01
[^issue-519]: Store when old rows fade per account, issue #519
[^issue-522]: Fade old rows in the panel, issue #522
[^issue-550]: Pass the reference to the screen in parts, issue #550
